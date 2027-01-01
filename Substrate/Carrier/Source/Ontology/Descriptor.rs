//! # Carrier::Ontology::Descriptor: the TypeDescriptor Container row and typed field/slot descriptors
//!
//! ## Contract
//!
//! - `TypeDescriptor = Container<TypeDescriptorKind>` is the universal
//!   Container row viewed as a type descriptor: `TypeID` is the
//!   `NoticeID`/`EntityID` identity, `Name` the canonical name,
//!   `Family`/`Category`/`MetaType` the closed classification,
//!   `Roles`/`Capabilities` the multi-valued role/capability profile, `Parents`
//!   the typed parent identities (no inheritance tree), `Fields`/`Slots` typed
//!   field and slot descriptors, `Relations` typed `TypeRelationRow` rows;
//!   typed `Facets` live on the Container `Facets` slot (never a stringly
//!   `HashMap<String, String>`).
//! - `TypeField`/`FieldDescriptor` is one typed field `{ Name, Type, Role,
//!   Required, Cardinality, Facet }`; `SlotDescriptor` is one typed slot `{
//!   Slot, Type, Required, Cardinality, Facet }` where `Slot::Enum` is the
//!   closed core slot family.
//! - Construction goes through `TypeDescriptor::New(...)`/`From_Body(...)` and
//!   the typed `With_*` builders; validation goes through the `Kind::Validate`
//!   hook (Container::Validate).
//!
//! ## Limits
//!
//! - Classification metadata only; registry/graph views live in `Registry`,
//!   validation in `Validation`, migration classification in the migration
//!   manifest.

// Closed core slot family: the type-level positions a `Kind` binds and a
// `Container` carries.
crate::Define_Closed_Module!(
	Slot,
	Default = Identity,
	Identity,
	Body,
	Status,
	Authority,
	Rule,
	Origin,
	Measure,
	Context,
	Channel,
	Link,
	Ability,
	View,
	Store,
	Layout,
	Wire,
	Shape,
	Facets,
	Name,
	Field,
	Relation,
	Member
);

/// One typed field of a `TypeDescriptor`: name, referenced type, role,
/// requirement and facet.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct TypeField {
	/// Canonical field name.
	pub Name: String,

	/// Referenced type identity (a TypeDescriptor TypeID).
	pub Type: super::Identity::TypeID,

	/// Role the field plays for its owning type.
	pub Role: TypeRole::Enum,

	/// Whether the field is required (L7: absence is Option<Value> or
	/// Placeholder, never null).
	pub Required: bool,

	/// Cardinality bound (0 = unbounded).
	pub Cardinality: u32,

	/// Closed facet family carrying the field's metadata.
	pub Facet: NoticeFacet::Enum,
}

/// Canonical alias: `FieldDescriptor` is `TypeField`.
pub type FieldDescriptor = TypeField;

/// One typed slot descriptor: a closed core slot bound to a referenced type.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct SlotDescriptor {
	/// Closed core slot position.
	pub Slot: Slot::Enum,

	/// Referenced type identity bound to the slot.
	pub Type: super::Identity::TypeID,

	/// Whether the slot is required.
	pub Required: bool,

	/// Cardinality bound (0 = unbounded).
	pub Cardinality: u32,

	/// Closed facet family carrying the slot's metadata.
	pub Facet: NoticeFacet::Enum,
}

/// Typed body row of one `TypeDescriptor` Container.
pub mod TypeDescriptorRow {
	/// One type descriptor row: identity, name, classification,
	/// roles/capabilities, parents, aliases, typed fields/slots/relations,
	/// module and source provenance.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Stable type identity (same space as `NoticeID`/`EntityID`).
		pub TypeID: super::super::Identity::TypeID,

		/// Canonical type name.
		pub Name: String,

		/// Closed type family.
		pub Family: super::super::Classification::TypeFamily::Enum,

		/// Closed concrete type category.
		pub Category: super::super::Classification::TypeCategory::Enum,

		/// Closed meta-type domain.
		pub MetaType: super::super::Classification::MetaType::Enum,

		/// Roles this type plays (multiple allowed).
		pub Roles: Vec<super::super::Classification::TypeRole::Enum>,

		/// Capabilities this type carries (multiple allowed).
		pub Capabilities: Vec<super::super::Capabilities::Capability::Enum>,

		/// Typed parent type identities (no inheritance tree; relations are
		/// Links).
		pub Parents: Vec<super::super::Identity::TypeID>,

		/// Canonical aliases of this type (e.g. Notice = Container).
		pub Aliases: Vec<String>,

		/// Typed field descriptors.
		pub Fields: Vec<super::TypeField>,

		/// Typed slot descriptors.
		pub Slots: Vec<super::SlotDescriptor>,

		/// Typed outgoing relation rows.
		pub Relations: Vec<super::super::Relations::TypeRelationRow::Struct>,

		/// Owning module path label.
		pub Module: String,

		/// Upstream/source provenance label.
		pub Source: String,
	}
}

/// Kind of the canonical `TypeDescriptor = Container<TypeDescriptorKind>` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeDescriptorKind;

impl Kind for TypeDescriptorKind {
	type Body = TypeDescriptorRow::Struct;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = Facets;

	const Name: &'static str = "TypeDescriptor";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		super::Validation::Validate_Descriptor_Body(Body)
	}
}

/// Canonical type descriptor: the universal Container row viewed as a type
/// descriptor.
pub type TypeDescriptor = Container<TypeDescriptorKind>;

impl TypeDescriptor {
	/// Builds one descriptor from identity and classification with default
	/// role/capability profile.
	pub fn New(
		TypeID: super::Identity::TypeID,
		Name: String,
		Family: TypeFamily::Enum,
		Category: TypeCategory::Enum,
		MetaType: MetaType::Enum,
	) -> Self {
		let Row = TypeDescriptorRow::Struct {
			TypeID: TypeID.clone(),
			Name,
			Family,
			Category,
			MetaType,
			..TypeDescriptorRow::Struct::default()
		};

		Self::From_Body(TypeID, Row)
	}

	/// Stable type identity of this descriptor.
	pub fn ID_Of(&self) -> &super::Identity::TypeID { &self.Body.TypeID }

	/// Canonical name of this descriptor.
	pub fn Name_Of(&self) -> &str { &self.Body.Name }

	/// Closed family of this descriptor.
	pub fn Family_Of(&self) -> TypeFamily::Enum { self.Body.Family }

	/// Closed category of this descriptor.
	pub fn Category_Of(&self) -> TypeCategory::Enum { self.Body.Category }

	/// Closed meta-type of this descriptor.
	pub fn MetaType_Of(&self) -> MetaType::Enum { self.Body.MetaType }

	/// Whether this type plays one role.
	pub fn Has_Role(&self, Role: TypeRole::Enum) -> bool {
		self.Body.Roles.contains(&Role)
	}

	/// Whether this type carries one capability.
	pub fn Has_Capability(&self, Value: Capability::Enum) -> bool {
		self.Body.Capabilities.contains(&Value)
	}

	/// Adds one role when absent.
	pub fn With_Role(mut self, Role: TypeRole::Enum) -> Self {
		if !self.Body.Roles.contains(&Role) {
			self.Body.Roles.push(Role);
		}
		self
	}

	/// Adds one capability when absent.
	pub fn With_Capability(mut self, Value: Capability::Enum) -> Self {
		if !self.Body.Capabilities.contains(&Value) {
			self.Body.Capabilities.push(Value);
		}
		self
	}

	/// Adds one parent identity when absent.
	pub fn With_Parent(mut self, Parent: super::Identity::TypeID) -> Self {
		if !self.Body.Parents.contains(&Parent) {
			self.Body.Parents.push(Parent);
		}
		self
	}

	/// Adds one canonical alias when absent.
	pub fn With_Alias(mut self, Alias: String) -> Self {
		if !self.Body.Aliases.contains(&Alias) {
			self.Body.Aliases.push(Alias);
		}
		self
	}

	/// Adds one typed field descriptor.
	pub fn With_Field(mut self, Field: TypeField) -> Self {
		self.Body.Fields.push(Field);
		self
	}

	/// Adds one typed slot descriptor.
	pub fn With_Slot(mut self, Slot: SlotDescriptor) -> Self {
		self.Body.Slots.push(Slot);
		self
	}

	/// Adds one typed relation row (filling Source with this TypeID when
	/// empty).
	pub fn With_Relation(mut self, Relation: TypeRelationRow::Struct) -> Self {
		let mut Row = Relation;
		if Row.Source.is_empty() {
			Row.Source = self.Body.TypeID.clone();
		}
		self.Body.Relations.push(Row);
		self
	}

	/// Outgoing relations of one closed relation family.
	pub fn Relations_Of(
		&self,
		Relation: TypeRelation::Enum,
	) -> Vec<&TypeRelationRow::Struct> {
		self.Body
			.Relations
			.iter()
			.filter(|Each| Each.Relation == Relation)
			.collect()
	}

	/// Typed facet row for one closed facet family.
	pub fn Facet_Of(&self, Kind: NoticeFacet::Enum) -> Option<&Facet> {
		self.Facets.Get(Kind)
	}

	/// Inserts or replaces one typed facet row on the Container `Facets` slot.
	pub fn With_Facet(&mut self, Row: Facet) -> &mut Self {
		self.Facets.Insert(Row);
		self
	}
}

use super::{
	Capabilities::Capability,
	Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
	Prelude::*,
	Relations::{TypeRelation, TypeRelationRow},
};
