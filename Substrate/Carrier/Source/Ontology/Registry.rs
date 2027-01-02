//! # Carrier::Ontology::Registry: TypeRegistry view over descriptors and TypeGraph Notice/Link graph
//!
//! ## Contract
//!
//! - `TypeRegistry = Container<TypeRegistryKind>` is the ONE typed registry
//!   view over `TypeDescriptor` rows keyed by `TypeID` in an ordered
//!   `BBTreeMap` (no parallel table, no duplicate index); `Register` keys by
//!   `Descriptor.Body.TypeID`, `Get` looks up one descriptor,
//!   `By_Family`/`By_Category`/`By_MetaType`/`By_Role`/`By_Capability` are
//!   typed filtered views, `Graph` projects the Notice/Link graph.
//! - `TypeGraph = Container<TypeGraphKind>` is the Notice/Link graph over
//!   descriptors: typed `Descriptors` nodes and `Relations` edges;
//!   `From_Registry` projects a registry, `Outgoing`/ `Incoming` index edges by
//!   `TypeID` (no stored adjacency copy).
//! - `TypeRegistry` is the canonical descriptor side of the Ontology
//!   Migration join: `MigrationRegistry` stores this registry plus resolved
//!   curated overrides, never a parallel entry row table.
//! - Validation goes through the `Kind::Validate` hooks
//!   (`Container::Validate`): descriptor bodies, unique keys, resolved relation
//!   targets and acyclic hierarchy/containment edges.
//!
//! ## Limits
//!
//! - In-memory typed view only; persistence lives in Store::Derived, generation
//!   in Maintain.

/// Typed body row of one `TypeRegistry` Container: descriptors keyed by TypeID.
pub mod TypeRegistryRow {
	use bbtree::unsync::BBTreeMap;

	/// One registry view row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Stable registry identity.
		pub RegistryID: String,

		/// Canonical registry name.
		pub Name: String,

		/// Descriptor rows keyed by their TypeID (ordered BBTreeMap, one
		/// owner).
		pub Descriptors: BBTreeMap<
			super::super::Identity::TypeID,
			super::super::Descriptor::TypeDescriptor,
		>,
	}
}

/// Kind of the canonical `TypeRegistry = Container<TypeRegistryKind>` view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeRegistryKind;

impl Kind for TypeRegistryKind {
	type Body = TypeRegistryRow::Struct;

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

	type Facets = NoFacets;

	const Name: &'static str = "TypeRegistry";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		super::Validation::Validate_Registry_Body(Body)
	}
}

/// Canonical type registry view: `Container<TypeRegistryKind>`.
pub type TypeRegistry = Container<TypeRegistryKind>;

impl TypeRegistry {
	/// Builds an empty canonical registry view.
	pub fn New() -> Self {
		Self::From_Body(
			String::from("TypeRegistry"),
			TypeRegistryRow::Struct {
				RegistryID: String::from("TypeRegistry"),
				..TypeRegistryRow::Struct::default()
			},
		)
	}

	/// Builds a registry from typed descriptors, keyed by each descriptor's
	/// TypeID.
	pub fn From_Descriptors(Descriptors: Vec<TypeDescriptor>) -> Self {
		let mut Registry = Self::New();

		for Descriptor in Descriptors {
			Registry.Register(Descriptor);
		}

		Registry
	}

	/// Inserts or replaces one descriptor keyed by its TypeID.
	pub fn Register(&mut self, Descriptor: TypeDescriptor) {
		let Key = Descriptor.Body.TypeID.clone();

		let _ = self.Body.Descriptors.insert(Key, Descriptor);
	}

	/// Builder form of `Register`.
	pub fn With(mut self, Descriptor: TypeDescriptor) -> Self {
		self.Register(Descriptor);

		self
	}

	/// Looks up one descriptor by TypeID.
	pub fn Get(
		&self,

		TypeID: &super::Identity::TypeID,
	) -> Option<&TypeDescriptor> {
		self.Body.Descriptors.get(TypeID)
	}

	/// Whether one descriptor exists for a TypeID.
	pub fn Contains(&self, TypeID: &super::Identity::TypeID) -> bool {
		self.Body.Descriptors.get(TypeID).is_some()
	}

	/// Number of descriptor rows.
	pub fn Len(&self) -> usize { self.Body.Descriptors.len() }

	/// Whether the registry holds no descriptor rows.
	pub fn Is_Empty(&self) -> bool { self.Body.Descriptors.is_empty() }

	/// Every descriptor row in ordered TypeID order.
	pub fn Descriptors(&self) -> Vec<&TypeDescriptor> {
		self.Body.Descriptors.values().collect()
	}

	/// Every registered TypeID in ordered order.
	pub fn Type_IDs(&self) -> Vec<super::Identity::TypeID> {
		self.Body
			.Descriptors
			.values()
			.map(|Each| Each.Body.TypeID.clone())
			.collect()
	}

	/// Descriptors in one closed family.
	pub fn By_Family(&self, Family: TypeFamily::Enum) -> Vec<&TypeDescriptor> {
		self.Body
			.Descriptors
			.values()
			.filter(|Each| Each.Body.Family == Family)
			.collect()
	}

	/// Descriptors in one closed category.
	pub fn By_Category(
		&self,

		Category: TypeCategory::Enum,
	) -> Vec<&TypeDescriptor> {
		self.Body
			.Descriptors
			.values()
			.filter(|Each| Each.Body.Category == Category)
			.collect()
	}

	/// Descriptors in one closed meta-type.
	pub fn By_MetaType(
		&self,

		MetaType: MetaType::Enum,
	) -> Vec<&TypeDescriptor> {
		self.Body
			.Descriptors
			.values()
			.filter(|Each| Each.Body.MetaType == MetaType)
			.collect()
	}

	/// Descriptors playing one role.
	pub fn By_Role(&self, Role: TypeRole::Enum) -> Vec<&TypeDescriptor> {
		self.Body
			.Descriptors
			.values()
			.filter(|Each| Each.Body.Roles.contains(&Role))
			.collect()
	}

	/// Descriptors carrying one capability.
	pub fn By_Capability(
		&self,

		Value: Capability::Enum,
	) -> Vec<&TypeDescriptor> {
		self.Body
			.Descriptors
			.values()
			.filter(|Each| Each.Body.Capabilities.contains(&Value))
			.collect()
	}

	/// Projects the typed Notice/Link graph over this registry.
	pub fn Graph(&self) -> TypeGraph { TypeGraph::From_Registry(self) }
}

/// Typed body row of one `TypeGraph` Container: descriptor nodes and relation
/// edges.
pub mod TypeGraphRow {
	/// One type graph row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Descriptor nodes of the graph.
		pub Descriptors: Vec<super::super::Descriptor::TypeDescriptor>,

		/// Typed relation edges of the graph.
		pub Relations: Vec<super::super::Relations::TypeRelationRow::Struct>,
	}
}

/// Kind of the canonical `TypeGraph = Container<TypeGraphKind>` Notice/Link
/// graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeGraphKind;

impl Kind for TypeGraphKind {
	type Body = TypeGraphRow::Struct;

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

	type Facets = NoFacets;

	const Name: &'static str = "TypeGraph";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		super::Validation::Validate_Graph_Body(Body)
	}
}

/// Canonical type graph: `Container<TypeGraphKind>` (Notice/Link graph over
/// descriptors).
pub type TypeGraph = Container<TypeGraphKind>;

impl TypeGraph {
	/// Builds an empty canonical type graph.
	pub fn New() -> Self {
		Self::From_Body(
			String::from("TypeGraph"),
			TypeGraphRow::Struct::default(),
		)
	}

	/// Projects a registry into its Notice/Link graph (descriptor nodes + their
	/// relation edges).
	pub fn From_Registry(Registry: &TypeRegistry) -> Self {
		let mut Graph = Self::New();

		for Descriptor in Registry.Body.Descriptors.values() {
			Graph
				.Body
				.Relations
				.extend(Descriptor.Body.Relations.iter().cloned());

			Graph.Body.Descriptors.push(Descriptor.clone());
		}

		Graph
	}

	/// Adds one descriptor node.
	pub fn Add_Descriptor(&mut self, Descriptor: TypeDescriptor) {
		self.Body.Descriptors.push(Descriptor);
	}

	/// Adds one typed relation edge.
	pub fn Add_Relation(&mut self, Relation: TypeRelationRow::Struct) {
		self.Body.Relations.push(Relation);
	}

	/// Looks up one descriptor node by TypeID.
	pub fn Descriptor(
		&self,

		TypeID: &super::Identity::TypeID,
	) -> Option<&TypeDescriptor> {
		self.Body.Descriptors.iter().find(|Each| &Each.Body.TypeID == TypeID)
	}

	/// Outgoing relation edges of one source TypeID.
	pub fn Outgoing(
		&self,

		Source: &super::Identity::TypeID,
	) -> Vec<&TypeRelationRow::Struct> {
		self.Body
			.Relations
			.iter()
			.filter(|Each| &Each.Source == Source)
			.collect()
	}

	/// Incoming relation edges of one target TypeID.
	pub fn Incoming(
		&self,

		Target: &super::Identity::TypeID,
	) -> Vec<&TypeRelationRow::Struct> {
		self.Body
			.Relations
			.iter()
			.filter(|Each| &Each.Target == Target)
			.collect()
	}
}

use bbtree::unsync::BBTreeMap;

use super::{
	Capabilities::Capability,
	Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
	Descriptor::TypeDescriptor,
	Prelude::*,
	Relations::TypeRelationRow,
};
