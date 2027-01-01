//! # Carrier::Ontology::Validation: typed validation laws for descriptors, relations, registries and graphs
//!
//! ## Contract
//!
//! - `Validate_Descriptor_Body`/`Validate_Descriptor` enforce: non-empty
//!   TypeID/Name, closed classification consistency
//!   (`TypeCategory::Family`/`MetaType::Family` match the declared family), at
//!   least one role and capability, no self-parent, unique
//!   parents/fields/slots, typed fields/slots, relation rows whose Source is
//!   the descriptor TypeID and whose Target is non-empty (L7 no null target, no
//!   self containment/hierarchy), and Container identity equal to body TypeID
//!   plus typed Facets validation.
//! - `Validate_Registry_Body` enforces every descriptor valid, keyed by its
//!   TypeID, every parent and relation target resolves inside the registry, and
//!   hierarchy/containment edges are acyclic (L4). `Validate_Graph_Body`
//!   enforces unique descriptor nodes, resolved edge endpoints and acyclic
//!   containment/hierarchy edges. `Validate_UniversalType_Body` requires a
//!   valid descriptor, roles and capabilities. `Is_Acyclic` is the shared DFS
//!   cycle law.
//!
//! ## Limits
//!
//! - Pure validation functions only; no I/O, no persistence and no generation.

/// Validates that a category and meta-type belong to the declared family.
pub fn Validate_Classification(
	Family: TypeFamily::Enum,

	Category: TypeCategory::Enum,

	MetaType: MetaType::Enum,
) -> Result<(), String> {
	if Category.Family() != Family {
		return Err(format!(
			"type category {} does not belong to family {}",
			Category.As_Str(),
			Family.As_Str()
		));
	}

	if MetaType.Family() != Family {
		return Err(format!(
			"type meta-type {} does not belong to family {}",
			MetaType.As_Str(),
			Family.As_Str()
		));
	}

	Ok(())
}

/// Validates one typed field descriptor.
pub fn Validate_Field(Field: &TypeField) -> Result<(), String> {
	if Field.Name.is_empty() {
		return Err(String::from("a type field needs a non-empty Name"));
	}

	if Field.Type.is_empty() {
		return Err(format!(
			"type field {} needs a non-empty Type",
			Field.Name
		));
	}

	Ok(())
}

/// Validates one typed slot descriptor.
pub fn Validate_Slot(Slot_Value: &SlotDescriptor) -> Result<(), String> {
	if Slot_Value.Type.is_empty() {
		return Err(format!(
			"slot {} needs a non-empty Type",
			Slot_Value.Slot.As_Str()
		));
	}

	Ok(())
}

/// Validates one typed relation row: non-empty Source/Target (L7), no self
/// containment/hierarchy.
pub fn Validate_Relation_Row(
	Row: &TypeRelationRow::Struct,
) -> Result<(), String> {
	if Row.Source.is_empty() {
		return Err(String::from("a type relation needs a non-empty Source"));
	}

	if Row.Target.is_empty() {
		return Err(String::from(
			"a type relation needs a non-empty Target (no null target, L7)",
		));
	}

	if Row.Source == Row.Target
		&& (Row.Relation.Is_Containment()
			|| matches!(
				Row.Relation,
				TypeRelation::Enum::IsA | TypeRelation::Enum::InstanceOf
			)) {
		return Err(format!(
			"type relation {} must not target its own source {}",
			Row.Relation.As_Str(),
			Row.Source
		));
	}

	Ok(())
}

/// Validates one descriptor body row.
pub fn Validate_Descriptor_Body(
	Body: &TypeDescriptorRow::Struct,
) -> Result<(), String> {
	if Body.TypeID.is_empty() {
		return Err(String::from("a type descriptor needs a non-empty TypeID"));
	}

	if Body.Name.is_empty() {
		return Err(format!(
			"type descriptor {} needs a non-empty Name",
			Body.TypeID
		));
	}

	Validate_Classification(Body.Family, Body.Category, Body.MetaType)?;

	if Body.Roles.is_empty() {
		return Err(format!(
			"type descriptor {} needs at least one role",
			Body.TypeID
		));
	}

	if Body.Capabilities.is_empty() {
		return Err(format!(
			"type descriptor {} needs at least one capability",
			Body.TypeID
		));
	}

	if Body.Parents.iter().any(|Each| Each == &Body.TypeID) {
		return Err(format!(
			"type descriptor {} must not be its own parent",
			Body.TypeID
		));
	}

	let mut Seen_Parents: Vec<&TypeID> = Vec::new();

	for Parent in &Body.Parents {
		if Seen_Parents.contains(&Parent) {
			return Err(format!(
				"type descriptor {} declares parent {} twice",
				Body.TypeID, Parent
			));
		}

		Seen_Parents.push(Parent);
	}

	let mut Seen_Fields: Vec<&str> = Vec::new();

	for Field in &Body.Fields {
		Validate_Field(Field)?;

		if Seen_Fields.contains(&Field.Name.as_str()) {
			return Err(format!(
				"type descriptor {} declares field {} twice",
				Body.TypeID, Field.Name
			));
		}

		Seen_Fields.push(Field.Name.as_str());
	}

	let mut Seen_Slots: Vec<Slot::Enum> = Vec::new();

	for Slot_Value in &Body.Slots {
		Validate_Slot(Slot_Value)?;

		if Seen_Slots.contains(&Slot_Value.Slot) {
			return Err(format!(
				"type descriptor {} declares slot {} twice",
				Body.TypeID,
				Slot_Value.Slot.As_Str()
			));
		}

		Seen_Slots.push(Slot_Value.Slot);
	}

	for Relation in &Body.Relations {
		Validate_Relation_Row(Relation)?;

		if Relation.Source != Body.TypeID {
			return Err(format!(
				"type descriptor {} relation source {} must equal the descriptor TypeID",
				Body.TypeID, Relation.Source
			));
		}
	}

	Ok(())
}

/// Validates one full descriptor Container row: body, identity and typed
/// facets.
pub fn Validate_Descriptor(Descriptor: &TypeDescriptor) -> Result<(), String> {
	Validate_Descriptor_Body(&Descriptor.Body)?;

	if Descriptor.NoticeID != Descriptor.Body.TypeID {
		return Err(format!(
			"type descriptor {} identity differs from body TypeID {}",
			Descriptor.NoticeID, Descriptor.Body.TypeID
		));
	}

	Descriptor.Facets.Validate()?;

	Ok(())
}

/// Validates one registry view: every descriptor valid, keyed by TypeID,
/// resolved targets and acyclic edges.
pub fn Validate_Registry_Body(
	Body: &TypeRegistryRow::Struct,
) -> Result<(), String> {
	if Body.RegistryID.is_empty() {
		return Err(String::from(
			"a type registry needs a non-empty RegistryID",
		));
	}

	let mut Edges: Vec<(TypeID, TypeID)> = Vec::new();

	for Descriptor in Body.Descriptors.values() {
		Validate_Descriptor(Descriptor)?;

		if Body.Descriptors.get(&Descriptor.Body.TypeID).is_none() {
			return Err(format!(
				"type registry is missing key {}",
				Descriptor.Body.TypeID
			));
		}

		for Parent in &Descriptor.Body.Parents {
			if Body.Descriptors.get(Parent).is_none() {
				return Err(format!(
					"type descriptor {} parent {} does not resolve",
					Descriptor.Body.TypeID, Parent
				));
			}

			Edges.push((Descriptor.Body.TypeID.clone(), Parent.clone()));
		}

		for Relation in &Descriptor.Body.Relations {
			if Body.Descriptors.get(&Relation.Target).is_none() {
				return Err(format!(
					"type descriptor {} relation target {} does not resolve",
					Descriptor.Body.TypeID, Relation.Target
				));
			}

			if Relation.Relation.Is_Containment()
				|| matches!(
					Relation.Relation,
					TypeRelation::Enum::IsA
						| TypeRelation::Enum::InstanceOf
						| TypeRelation::Enum::DerivedFrom
				) {
				Edges.push((Relation.Source.clone(), Relation.Target.clone()));
			}
		}
	}

	if !Is_Acyclic(&Edges) {
		return Err(String::from(
			"type hierarchy/containment edges must be acyclic (L4)",
		));
	}

	Ok(())
}

/// Validates one graph view: unique descriptor nodes, resolved edge endpoints
/// and acyclic edges.
pub fn Validate_Graph_Body(Body: &TypeGraphRow::Struct) -> Result<(), String> {
	let mut Seen: Vec<TypeID> = Vec::new();

	for Descriptor in &Body.Descriptors {
		Validate_Descriptor(Descriptor)?;

		if Seen.contains(&Descriptor.Body.TypeID) {
			return Err(format!(
				"type graph declares descriptor {} twice",
				Descriptor.Body.TypeID
			));
		}

		Seen.push(Descriptor.Body.TypeID.clone());
	}

	let mut Edges: Vec<(TypeID, TypeID)> = Vec::new();

	for Relation in &Body.Relations {
		Validate_Relation_Row(Relation)?;

		if !Body
			.Descriptors
			.iter()
			.any(|Each| Each.Body.TypeID == Relation.Source)
		{
			return Err(format!(
				"type graph relation source {} does not resolve",
				Relation.Source
			));
		}

		if !Body
			.Descriptors
			.iter()
			.any(|Each| Each.Body.TypeID == Relation.Target)
		{
			return Err(format!(
				"type graph relation target {} does not resolve",
				Relation.Target
			));
		}

		if Relation.Relation.Is_Containment()
			|| matches!(
				Relation.Relation,
				TypeRelation::Enum::IsA
					| TypeRelation::Enum::InstanceOf
					| TypeRelation::Enum::DerivedFrom
			) {
			Edges.push((Relation.Source.clone(), Relation.Target.clone()));
		}
	}

	if !Is_Acyclic(&Edges) {
		return Err(String::from(
			"type graph hierarchy/containment edges must be acyclic (L4)",
		));
	}

	Ok(())
}

/// Validates one universal type metadata view: valid descriptor, non-empty
/// roles and capabilities.
pub fn Validate_UniversalType_Body(
	Body: &UniversalTypeRow::Struct,
) -> Result<(), String> {
	let Descriptor = match Body.Descriptor.as_ref() {
		Some(Each) => Each,

		None => {
			return Err(String::from("a universal type needs a descriptor"));
		},
	};

	Validate_Descriptor(Descriptor)?;

	if Body.Roles.is_empty() {
		return Err(String::from("a universal type needs at least one role"));
	}

	if Body.Capabilities.is_empty() {
		return Err(String::from(
			"a universal type needs at least one capability",
		));
	}

	Ok(())
}

/// Shared acyclicity law over typed edges (DFS three-colour marking).
pub fn Is_Acyclic(Edges: &[(TypeID, TypeID)]) -> bool {
	let mut State: BBTreeMap<TypeID, u8> = BBTreeMap::new();

	let mut Nodes: Vec<TypeID> = Vec::new();

	for (From, To) in Edges {
		if !Nodes.contains(From) {
			Nodes.push(From.clone());
		}

		if !Nodes.contains(To) {
			Nodes.push(To.clone());
		}
	}

	for Node in &Nodes {
		if !Visit_Node(Node, Edges, &mut State) {
			return false;
		}
	}

	true
}

fn Visit_Node(
	Node: &TypeID,

	Edges: &[(TypeID, TypeID)],

	State: &mut BBTreeMap<TypeID, u8>,
) -> bool {
	let Mark = State.get(Node).copied().unwrap_or(0);

	if Mark == 1 {
		return false;
	}

	if Mark == 2 {
		return true;
	}

	let _ = State.insert(Node.clone(), 1);

	for (From, To) in Edges {
		if From == Node && !Visit_Node(To, Edges, State) {
			return false;
		}
	}

	let _ = State.insert(Node.clone(), 2);

	true
}

use bbtree::unsync::BBTreeMap;

use super::{
	Classification::{MetaType, TypeCategory, TypeFamily},
	Descriptor::{
		Slot,
		SlotDescriptor,
		TypeDescriptor,
		TypeDescriptorRow,
		TypeField,
	},
	Identity::TypeID,
	Prelude::*,
	Registry::{TypeGraphRow, TypeRegistryRow},
	Relations::{TypeRelation, TypeRelationRow},
	UniversalType::UniversalTypeRow,
};
