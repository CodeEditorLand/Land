//! # LibraryStore::Derived::Ontology: TypeDescriptor rows and TypeRegistry/TypeGraph read models in redb
//!
//! ## Contract
//!
//! - `Rows(<TypeRegistry>, <Source_Digest>)` MUST project every canonical
//!   `Carrier::Ontology::Descriptor::TypeDescriptor` row into one
//!   `Kind::DerivedKindEnum::TypeDescriptor` row keyed by its `TypeID`
//!   (`NoticeID`): the canonical Container slot columns (`NoticeID`, `Status`,
//!   `Authority`, `Rule.*`, `Origin.*`, `Measure.*`, `Context.*`, `Channel.*`,
//!   `Link.*`, `Ability.*`, `View.*`, `Store.*`, `Layout.*`, `Wire.*`,
//!   `Shape.*` and the typed `Facets.<Name>` facet columns) plus the declared
//!   Body columns `TypeID`, `Name`, `Family`, `Category`, `MetaType`, `Roles`,
//!   `Capabilities`, `Parents`, `Aliases`, `Fields`, `Slots`, `Relations`,
//!   `Module` and `Source`. `Fields`, `Slots` and `Relations` use the shared
//!   lossless length-prefixed `Derived::TextRow` encoding, so arbitrary label
//!   text round-trips.
//! - `Descriptor_From_Row` MUST rebuild one canonical `TypeDescriptor` from a
//!   published row, refusing another kind, a key disagreeing with `TypeID`, an
//!   unknown closed `Family`/`Category`/`MetaType`/`Role`/`Capability`/`Slot`/
//!   `Relation`/`Facet` label, a malformed typed row encoding and an invalid
//!   canonical slot column. `Registry_From_Rows` / `Graph_From_Rows` MUST
//!   derive the typed read models from those canonical rows and run the
//!   Ontology laws through `Carrier::Ontology::Validation`:
//!   `Validate_Descriptor_Body` (family/category/meta consistency, roles,
//!   capabilities, unique parents/fields/slots, relation source/target),
//!   `Validate_Registry_Body` (resolved parent and relation targets, acyclic
//!   hierarchy/containment edges) and `Validate_Graph_Body` (unique nodes,
//!   resolved endpoints, acyclic edges).
//! - There is ONE persisted kind (`TypeDescriptor`); `TypeRegistry` and
//!   `TypeGraph` are typed projections derived from the canonical rows, never
//!   parallel tables or JSON. `Publish` validates the registry and graph laws,
//!   publishes through `Derived::Publish::Fn` and then validates the persisted
//!   rows by reading them back; `Read` / `Read_Graph` / `Validate` read the
//!   persisted rows through `Derived::Read::Fn` and fail closed on any law
//!   violation. Published rows project to `Store::Knowledge::Carrier`
//!   Container/facet rows through the existing `Knowledge::Carrier::Project`.
//!
//! ## Limits
//!
//! - Projection, read models and law validation only; the source scan lives in
//!   `Maintain.DeriveTransport.Project.TypeShape`, and the Ontology row/
//!   registry/graph algebra lives in `Carrier::Ontology`.

/// Producer provenance stamped on every published TypeDescriptor row.
pub const Provenance: &str = "Maintain.Codegen.Transport@TypeDescriptor/1";

/// Project every descriptor of one registry into canonical TypeDescriptor
/// derived rows.
pub fn Rows(
	Registry: &TypeRegistry,

	Source_Digest: &str,
) -> Vec<Row::DerivedRowType> {
	Registry
		.Descriptors()
		.into_iter()
		.map(|Descriptor| Descriptor_Row(Descriptor, Source_Digest))
		.collect()
}

/// Project one canonical TypeDescriptor Container into its derived row.
pub fn Descriptor_Row(
	Descriptor: &TypeDescriptor,

	Source_Digest: &str,
) -> Row::DerivedRowType {
	let Body = &Descriptor.Body;

	let Roles: Vec<String> =
		Body.Roles.iter().map(|Each| Each.As_Str().to_string()).collect();

	let Capabilities: Vec<String> = Body
		.Capabilities
		.iter()
		.map(|Each| Each.As_Str().to_string())
		.collect();

	let Fields: Vec<String> = Body.Fields.iter().map(Encode_Field).collect();

	let Slots: Vec<String> = Body.Slots.iter().map(Encode_Slot).collect();

	let Relations: Vec<String> =
		Body.Relations.iter().map(Encode_Relation).collect();

	let Origin = Carrier::OriginFields {
		Generator: match Descriptor.Origin.Generator.is_empty() {
			true => Provenance.to_string(),

			false => Descriptor.Origin.Generator.clone(),
		},

		Upstream_Version: Descriptor.Origin.Upstream_Version.clone(),

		Upstream_Digest: match Descriptor.Origin.Upstream_Digest.is_empty() {
			true => Source_Digest.to_string(),

			false => Descriptor.Origin.Upstream_Digest.clone(),
		},

		Certificate: Descriptor.Origin.Certificate.clone(),

		Source: Descriptor.Origin.Source.clone(),
	};

	let Container = Row::DerivedContainer::From_Parts(
		Descriptor.NoticeID.clone(),
		Row::Body::RowBodyRow {
			Slots: vec![
				List_Column("Aliases", &Body.Aliases),
				List_Column("Capabilities", &Capabilities),
				Text_Column("Category", Body.Category.As_Str()),
				List_Column("Fields", &Fields),
				Text_Column("Family", Body.Family.As_Str()),
				Text_Column("MetaType", Body.MetaType.As_Str()),
				Text_Column("Module", &Body.Module),
				Text_Column("Name", &Body.Name),
				List_Column("Parents", &Body.Parents),
				List_Column("Relations", &Relations),
				List_Column("Roles", &Roles),
				List_Column("Slots", &Slots),
				Text_Column("Source", &Body.Source),
				Text_Column("TypeID", &Body.TypeID),
			],
		},
		Descriptor.Status,
		Descriptor.Authority.clone(),
		Descriptor.Rule.clone(),
		Origin,
		Descriptor.Measure.clone(),
		Descriptor.Context.clone(),
		Descriptor.Link.clone(),
		Descriptor.Ability.clone(),
		Descriptor.View.clone(),
		Descriptor.Store.clone(),
		Descriptor.Layout.clone(),
		Descriptor.Wire.clone(),
		Descriptor.Shape.clone(),
		Descriptor.Channel.clone(),
		Descriptor.Facets.Rows.values().map(|Each| Each.Body.clone()).collect(),
	);

	Row::DerivedRowType::From_Container(
		Kind::DerivedKindEnum::TypeDescriptor,
		&Container,
	)
}

/// Rebuild one canonical TypeDescriptor from a published derived row.
pub fn Descriptor_From_Row(
	Row: &Row::DerivedRowType,
) -> Result<TypeDescriptor, String> {
	if Row.Kind != Kind::DerivedKindEnum::TypeDescriptor {
		return Err(format!(
			"type-descriptor: derived row `{}` belongs to kind `{}`",
			Row.Key,
			Row.Kind.Name()
		));
	}

	let TypeID_Text = Row.Column_Text("TypeID");

	if TypeID_Text.is_empty() {
		return Err(format!(
			"type-descriptor: derived row `{}` has no TypeID",
			Row.Key
		));
	}

	if TypeID_Text != Row.Key {
		return Err(format!(
			"type-descriptor: derived row key `{}` disagrees with TypeID `{TypeID_Text}`",
			Row.Key
		));
	}

	let Family_Text = Row.Column_Text("Family");

	let Family = TypeFamily::Enum::From_Str(&Family_Text).ok_or_else(|| {
		format!(
			"type-descriptor: derived row `{}` has unknown Family `{Family_Text}`",
			Row.Key
		)
	})?;

	let Category_Text = Row.Column_Text("Category");

	let Category =
		TypeCategory::Enum::From_Str(&Category_Text).ok_or_else(|| {
			format!(
				"type-descriptor: derived row `{}` has unknown Category `{Category_Text}`",
				Row.Key
			)
		})?;

	let MetaType_Text = Row.Column_Text("MetaType");

	let MetaType =
		MetaType::Enum::From_Str(&MetaType_Text).ok_or_else(|| {
			format!(
				"type-descriptor: derived row `{}` has unknown MetaType `{MetaType_Text}`",
				Row.Key
			)
		})?;

	let mut Roles: Vec<TypeRole::Enum> = Vec::new();

	for Each in Row.Column_List("Roles") {
		let Role = TypeRole::Enum::From_Str(&Each).ok_or_else(|| {
			format!(
				"type-descriptor: derived row `{}` has unknown Role `{Each}`",
				Row.Key
			)
		})?;

		Roles.push(Role);
	}

	let mut Capabilities: Vec<Capability::Enum> = Vec::new();

	for Each in Row.Column_List("Capabilities") {
		let Capability_Value =
			Capability::Enum::From_Str(&Each).ok_or_else(|| {
				format!(
					"type-descriptor: derived row `{}` has unknown Capability `{Each}`",
					Row.Key
				)
			})?;

		Capabilities.push(Capability_Value);
	}

	let Parents = Row.Column_List("Parents");

	let Aliases = Row.Column_List("Aliases");

	let mut Fields: Vec<TypeField> = Vec::new();

	for Each in Row.Column_List("Fields") {
		Fields.push(Decode_Field(&Each, Row.Key.as_str())?);
	}

	let mut Slot_Descriptors: Vec<SlotDescriptor> = Vec::new();

	for Each in Row.Column_List("Slots") {
		Slot_Descriptors.push(Decode_Slot(&Each, Row.Key.as_str())?);
	}

	let mut Relations: Vec<TypeRelationRow::Struct> = Vec::new();

	for Each in Row.Column_List("Relations") {
		Relations.push(Decode_Relation(&Each, Row.Key.as_str())?);
	}

	let Body = TypeDescriptorRow::Struct {
		TypeID: TypeID_Text,

		Name: Row.Column_Text("Name"),

		Family,

		Category,

		MetaType,

		Roles,

		Capabilities,

		Parents,

		Aliases,

		Fields,

		Slots: Slot_Descriptors,

		Relations,

		Module: Row.Column_Text("Module"),

		Source: Row.Column_Text("Source"),
	};

	let Container = Row.Container();

	let mut Facets = Facets::New();

	for Each in &Container.Facets {
		Facets.Insert(Facet::From_Body(Each.ID.clone(), Each.clone()));
	}

	let Descriptor = TypeDescriptor::From_Parts(
		Container.NoticeID.clone(),
		Body,
		Container.Status,
		Container.Authority.clone(),
		Container.Rule.clone(),
		Container.Origin.clone(),
		Container.Measure.clone(),
		Container.Context.clone(),
		Container.Link.clone(),
		Container.Ability.clone(),
		Container.View.clone(),
		Container.Store.clone(),
		Container.Layout.clone(),
		Container.Wire.clone(),
		Container.Shape.clone(),
		Container.Channel.clone(),
		Facets,
	);

	Carrier::Ontology::Validation::Validate_Descriptor(&Descriptor)?;

	Ok(Descriptor)
}

/// Derive the typed TypeRegistry read model from canonical TypeDescriptor rows.
pub fn Registry_From_Rows(
	Rows: &[Row::DerivedRowType],
) -> Result<TypeRegistry, String> {
	Ok(Read_Models(Rows)?.0)
}

/// Derive the typed TypeGraph read model from canonical TypeDescriptor rows.
pub fn Graph_From_Rows(
	Rows: &[Row::DerivedRowType],
) -> Result<TypeGraph, String> {
	Ok(Read_Models(Rows)?.1)
}

/// Run every Ontology law on canonical TypeDescriptor rows.
pub fn Validate_Rows(Rows: &[Row::DerivedRowType]) -> Result<(), String> {
	Read_Models(Rows).map(|_| ())
}

/// Publish canonical TypeDescriptor rows, then validate the persisted rows.
pub fn Publish(
	Store_Path: &Path,

	Registry: &TypeRegistry,

	Source_Digest: &str,
) -> Result<usize, String> {
	Carrier::Ontology::Validation::Validate_Registry_Body(&Registry.Body)?;

	let Graph = Registry.Graph();

	Carrier::Ontology::Validation::Validate_Graph_Body(&Graph.Body)?;

	let Rows = Rows(Registry, Source_Digest);

	let Count = match Rows.is_empty() {
		true => {
			crate::Derived::Replace::Fn(
				Store_Path,
				Kind::DerivedKindEnum::TypeDescriptor,
				&[],
			)?
		},

		false => crate::Derived::Publish::Fn(Store_Path, &Rows)?,
	};

	Validate(Store_Path)?;

	Ok(Count)
}

/// Read the persisted TypeDescriptor rows as a law-valid TypeRegistry.
pub fn Read(Store_Path: &Path) -> Result<TypeRegistry, String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::TypeDescriptor,
	)?;

	Registry_From_Rows(&Stored)
}

/// Read the persisted TypeDescriptor rows as a law-valid TypeGraph.
pub fn Read_Graph(Store_Path: &Path) -> Result<TypeGraph, String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::TypeDescriptor,
	)?;

	Graph_From_Rows(&Stored)
}

/// Validate the persisted TypeDescriptor rows against every Ontology law.
pub fn Validate(Store_Path: &Path) -> Result<(), String> {
	let Stored = crate::Derived::Read::Fn(
		Store_Path,
		Kind::DerivedKindEnum::TypeDescriptor,
	)?;

	Validate_Rows(&Stored)
}

fn Read_Models(
	Rows: &[Row::DerivedRowType],
) -> Result<(TypeRegistry, TypeGraph), String> {
	let mut Registry = TypeRegistry::New();

	for Row in Rows {
		let Descriptor = Descriptor_From_Row(Row)?;

		let TypeID_Value = Descriptor.Body.TypeID.clone();

		if Registry.Contains(&TypeID_Value) {
			return Err(format!(
				"type-descriptor: duplicate TypeID `{TypeID_Value}`"
			));
		}

		Registry.Register(Descriptor);
	}

	Carrier::Ontology::Validation::Validate_Registry_Body(&Registry.Body)?;

	let Graph = Registry.Graph();

	Carrier::Ontology::Validation::Validate_Graph_Body(&Graph.Body)?;

	Ok((Registry, Graph))
}

fn Encode_Field(Field: &TypeField) -> String {
	let Cardinality = Field.Cardinality.to_string();

	TextRow::Encode(&[
		Field.Name.as_str(),
		Field.Type.as_str(),
		Field.Role.As_Str(),
		Required_Text(Field.Required),
		Cardinality.as_str(),
		Field.Facet.As_Str(),
	])
}

fn Decode_Field(Text: &str, Row_Key: &str) -> Result<TypeField, String> {
	let Fields = TextRow::Decode(Text, 6).map_err(|Why| {
		format!("type-descriptor: row `{Row_Key}` field: {Why}")
	})?;

	let Role = TypeRole::Enum::From_Str(&Fields[2]).ok_or_else(|| {
		format!(
			"type-descriptor: row `{Row_Key}` field `{}` has unknown Role `{}`",
			Fields[0], Fields[2]
		)
	})?;

	let Cardinality: u32 = Fields[4].parse().map_err(|_| {
		format!(
			"type-descriptor: row `{Row_Key}` field `{}` has invalid Cardinality `{}`",
			Fields[0], Fields[4]
		)
	})?;

	let Facet = NoticeFacet::From_Str(&Fields[5]).ok_or_else(|| {
		format!(
			"type-descriptor: row `{Row_Key}` field `{}` has unknown Facet `{}`",
			Fields[0], Fields[5]
		)
	})?;

	Ok(TypeField {
		Name: Fields[0].clone(),
		Type: Fields[1].clone(),
		Role,
		Required: Decode_Required(&Fields[3], Row_Key)?,
		Cardinality,
		Facet,
	})
}

fn Encode_Slot(Slot_Value: &SlotDescriptor) -> String {
	let Cardinality = Slot_Value.Cardinality.to_string();

	TextRow::Encode(&[
		Slot_Value.Slot.As_Str(),
		Slot_Value.Type.as_str(),
		Required_Text(Slot_Value.Required),
		Cardinality.as_str(),
		Slot_Value.Facet.As_Str(),
	])
}

fn Decode_Slot(Text: &str, Row_Key: &str) -> Result<SlotDescriptor, String> {
	let Fields = TextRow::Decode(Text, 5).map_err(|Why| {
		format!("type-descriptor: row `{Row_Key}` slot: {Why}")
	})?;

	let Slot_Value = Slot::Enum::From_Str(&Fields[0]).ok_or_else(|| {
		format!(
			"type-descriptor: row `{Row_Key}` slot has unknown Slot `{}`",
			Fields[0]
		)
	})?;

	let Cardinality: u32 = Fields[3].parse().map_err(|_| {
		format!(
			"type-descriptor: row `{Row_Key}` slot `{}` has invalid Cardinality `{}`",
			Fields[0], Fields[3]
		)
	})?;

	let Facet = NoticeFacet::From_Str(&Fields[4]).ok_or_else(|| {
		format!(
			"type-descriptor: row `{Row_Key}` slot `{}` has unknown Facet `{}`",
			Fields[0], Fields[4]
		)
	})?;

	Ok(SlotDescriptor {
		Slot: Slot_Value,
		Type: Fields[1].clone(),
		Required: Decode_Required(&Fields[2], Row_Key)?,
		Cardinality,
		Facet,
	})
}

fn Encode_Relation(Relation: &TypeRelationRow::Struct) -> String {
	let Cardinality = Relation.Cardinality.to_string();

	TextRow::Encode(&[
		Relation.Source.as_str(),
		Relation.Target.as_str(),
		Relation.Relation.As_Str(),
		Relation.Label.as_str(),
		Relation.Role.As_Str(),
		Cardinality.as_str(),
		Required_Text(Relation.Required),
	])
}

fn Decode_Relation(
	Text: &str,

	Row_Key: &str,
) -> Result<TypeRelationRow::Struct, String> {
	let Fields = TextRow::Decode(Text, 7).map_err(|Why| {
		format!("type-descriptor: row `{Row_Key}` relation: {Why}")
	})?;

	let Relation =
		TypeRelation::Enum::From_Str(&Fields[2]).ok_or_else(|| {
			format!(
				"type-descriptor: row `{Row_Key}` relation has unknown Relation `{}`",
				Fields[2]
			)
		})?;

	let Role = TypeRole::Enum::From_Str(&Fields[4]).ok_or_else(|| {
		format!(
			"type-descriptor: row `{Row_Key}` relation has unknown Role `{}`",
			Fields[4]
		)
	})?;

	let Cardinality: u32 = Fields[5].parse().map_err(|_| {
		format!(
			"type-descriptor: row `{Row_Key}` relation has invalid Cardinality `{}`",
			Fields[5]
		)
	})?;

	Ok(TypeRelationRow::Struct {
		Source: Fields[0].clone(),
		Target: Fields[1].clone(),
		Relation,
		Label: Fields[3].clone(),
		Role,
		Cardinality,
		Required: Decode_Required(&Fields[6], Row_Key)?,
	})
}

fn Required_Text(Required: bool) -> &'static str {
	if Required { "1" } else { "0" }
}

fn Decode_Required(Text: &str, Row_Key: &str) -> Result<bool, String> {
	match Text {
		"1" => Ok(true),

		"0" => Ok(false),

		Other => {
			Err(format!(
				"type-descriptor: row `{Row_Key}` has invalid Required flag `{Other}`"
			))
		},
	}
}

fn Text_Column(Name: &str, Content: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Content.to_string()),
	}
}

fn List_Column(Name: &str, Items: &[String]) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::TextList(Items.to_vec()),
	}
}

use std::path::Path;

use Carrier::{
	Facet,
	Facets,
	NoticeFacet,
	Ontology::{
		Capabilities::Capability,
		Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
		Descriptor::{
			Slot,
			SlotDescriptor,
			TypeDescriptor,
			TypeDescriptorRow,
			TypeField,
		},
		Registry::{TypeGraph, TypeRegistry},
		Relations::{TypeRelation, TypeRelationRow},
	},
};

use super::{Column, Kind, Row, TextRow, Value};
