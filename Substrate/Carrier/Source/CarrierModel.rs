//! # Carrier::CarrierModel: Carrier<S: Sort>, Sort markers, Entity sum, Atom, Universe, Nest and ContainerGraph
//!
//! ## Contract
//!
//! - `Sort` indexes the semantic carrier family: `SchemaSort`, `ValueSort`,
//!   `EntitySort`, `RefSort`, `GraphSort`, `QuantitySort`, `OperationSort`,
//!   `EffectSort`, `ProcessSort`, `UniverseSort`; each carries `Name`,
//!   stratified `Level` and its concrete `Value` carrier.
//! - `Carrier<S: Sort>` is the typed carrier wrapper (`Value: S::Value`);
//!   `EntityCarrier = Carrier<EntitySort>`; `Entity = Container | Link | Facet
//!   | Channel | Placeholder | Atom`.
//! - `Atom` is the minimal Entity with no required child Containers; primitive
//!   value atoms are slot payload types (Value, Literal, Data, Bytes, Text,
//!   Number, Bool, Null, Tuple, List, Map, Set, Option, Result, Either).
//! - `Nest = Container<ContainerKind>`; `ContainerRef = Resolved(EntityID,
//!   TypeTag) | Inline(Atom) | Pending(PlaceholderID)`; `ContainerGraph {
//!   Containers, Links }` owns the typed graph with acyclic Contains/PartOf and
//!   derived `Members`/`Children` views (no stored child list).
//! - `Universe = Container<UniverseSubject>` holds the carrier sorts, graph,
//!   schema, mechanisms, connectors, projections, boundaries and store; it
//!   excludes itself from its member set and stratified levels prevent
//!   self-membership.
//! - `NodeKind::Enum` is the closed graph node-kind family.
//!
//! ## Limits
//!
//! - In-memory typed algebra only; persistence, derivation and projection stay
//!   with Store::Derived and Maintain codegen owners.

/// Stable entity identity (same canonical space as NoticeID).
pub type EntityID = String;

use crate::{LinkRow, RelationKind};

/// Type tag carried by a resolved container reference.
pub type TypeTag = String;

/// Placeholder identity carried by a pending container reference.
pub type PlaceholderID = String;

/// Link reference identity.
pub type LinkRef = String;

// Closed sort family indexing the carrier algebra.
crate::Define_Closed_Module!(
	SortKind,

	Default = Schema,

	Schema,

	Value,

	Entity,

	Ref,

	Graph,

	Quantity,

	Operation,

	Effect,

	Process,

	Universe
);

impl SortKind::Enum {

	/// Stratification level of this sort (Universe is the highest).
	pub const fn Level(self) -> u8 {
		match self {
			Self::Schema => 0,

			Self::Value => 0,

			Self::Quantity => 0,

			Self::Entity => 1,

			Self::Ref => 2,

			Self::Operation => 2,

			Self::Effect => 2,

			Self::Graph => 3,

			Self::Process => 3,

			Self::Universe => 4,
		}
	}
}

/// Sort trait: each sort names its carrier payload and stratification level.
pub trait Sort: 'static {

	/// Canonical sort label.
	const Name: &'static str;

	/// Stratification level; higher levels may contain lower levels, never
	/// themselves.
	const Level: u8;

	/// Concrete carrier payload type of this sort.
	type Value;
}

/// Schema sort carrier payload: one typed schema descriptor.
pub mod SchemaFields {
	/// One schema carrier payload.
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
		/// Schema name.
		pub Name: String,
		/// Declared columns.
		pub Columns: Vec<String>,
		/// Canonical shape/signature label.
		pub Shape: String,
		/// Schema version.
		pub Version: String,
	}
}
/// Operation sort carrier payload: one typed operation descriptor.
pub mod OperationFields {
	/// One operation carrier payload.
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
		/// Operation name.
		pub Name: String,
		/// Operation kind label.
		pub Kind: String,
		/// Input type label.
		pub Input: String,
		/// Output type label.
		pub Output: String,
		/// Owning plane/owner.
		pub Owner: String,
	}
}
/// Effect sort carrier payload: one typed action/result descriptor.
pub mod EffectFields {
	/// One effect carrier payload.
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
		/// Action type label.
		pub Action: String,
		/// Result type label.
		pub Result: String,
		/// Owning plane/owner.
		pub Owner: String,
		/// Provenance label.
		pub Provenance: String,
	}
}
/// Process sort carrier payload: one typed process descriptor.
pub mod ProcessFields {
	/// One process carrier payload.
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
		/// Stable process identity.
		pub ID: String,
		/// Process name.
		pub Name: String,
		/// Process kind label.
		pub Kind: String,
		/// Owning plane/owner.
		pub Owner: String,
		/// Lifecycle/status label.
		pub Status: String,
		/// Provenance label.
		pub Provenance: String,
		/// Portable weight.
		pub Weight: u32,
	}
}

/// Primitive value atoms: slot payload types, not Container rows unless wrapped
/// by a Kind.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Atom {
	/// Named value.
	Value(String),
	/// Literal text.
	Literal(String),
	/// Raw data bytes.
	Data(Vec<u8>),
	/// Byte sequence.
	Bytes(Vec<u8>),
	/// Text payload.
	Text(String),
	/// Numeric payload.
	Number(f64),
	/// Boolean payload.
	Bool(bool),
	/// Null/absence payload.
	Null,
	/// Ordered tuple of atoms.
	Tuple(Vec<Atom>),
	/// List of atoms.
	List(Vec<Atom>),
	/// Key/value atom pairs.
	Map(Vec<(Atom, Atom)>),
	/// Set of atoms.
	Set(Vec<Atom>),
	/// Optional atom.
	Option(Option<Box<Atom>>),
	/// Result atom (Ok/Err).
	Result(Result<Box<Atom>, Box<Atom>>),
	/// Either atom (left/right).
	Either(Result<Box<Atom>, Box<Atom>>),
}
impl PartialEq for Atom {
	fn eq(&self, Other: &Self) -> bool {
		match (self, Other) {
			(Atom::Value(A), Atom::Value(B)) => A == B,
			(Atom::Literal(A), Atom::Literal(B)) => A == B,
			(Atom::Data(A), Atom::Data(B)) => A == B,
			(Atom::Bytes(A), Atom::Bytes(B)) => A == B,
			(Atom::Text(A), Atom::Text(B)) => A == B,
			(Atom::Number(A), Atom::Number(B)) => A.total_cmp(B).is_eq(),
			(Atom::Bool(A), Atom::Bool(B)) => A == B,
			(Atom::Null, Atom::Null) => true,
			(Atom::Tuple(A), Atom::Tuple(B)) => A == B,
			(Atom::List(A), Atom::List(B)) => A == B,
			(Atom::Map(A), Atom::Map(B)) => A == B,
			(Atom::Set(A), Atom::Set(B)) => A == B,
			(Atom::Option(A), Atom::Option(B)) => A == B,
			(Atom::Result(A), Atom::Result(B)) => A == B,
			(Atom::Either(A), Atom::Either(B)) => A == B,
			_ => false,
		}
	}
}
impl Eq for Atom {}

// Closed entity-kind family of the Carrier<EntitySort> sum.
crate::Define_Closed_Module!(
	EntityKind,
	Default = Container,
	Container,
	Link,
	Facet,
	Channel,
	Placeholder,
	Atom
);

/// Container reference: resolved identity, inline atom or pending placeholder.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ContainerRef {
	/// Resolved entity identity and type tag.
	Resolved(EntityID, TypeTag),
	/// Inline atom value.
	Inline(Atom),
	/// Pending placeholder identity.
	Pending(PlaceholderID),
}
impl Default for ContainerRef {
	fn default() -> Self {
		ContainerRef::Resolved(String::new(), String::new())
	}
}
impl ContainerRef {
	/// Resolved identity when this reference is resolved.
	pub fn EntityID(&self) -> Option<&str> {
		match self {
			ContainerRef::Resolved(ID, _) => Some(ID.as_str()),
			_ => None,
		}
	}
	/// Whether the reference is a resolved entity.
	pub fn Is_Resolved(&self) -> bool {
		matches!(self, ContainerRef::Resolved(_, _))
	}
	/// Whether the reference is a pending placeholder.
	pub fn Is_Pending(&self) -> bool {
		matches!(self, ContainerRef::Pending(_))
	}
	/// Validates the reference shape (non-empty identity/placeholder).
	pub fn Validate(&self) -> Result<(), String> {
		match self {
			ContainerRef::Resolved(ID, _) if ID.trim().is_empty() => {
				Err(String::from(
					"container-ref: resolved entity id must not be empty",
				))
			},
			ContainerRef::Pending(ID) if ID.trim().is_empty() => {
				Err(String::from(
					"container-ref: pending placeholder id must not be empty",
				))
			},
			_ => Ok(()),
		}
	}
}

/// Derived Members view over Contains/PartOf links (no parallel child-list
/// storage).
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Members {
	/// Parent container identity.
	pub Parent: EntityID,
	/// Member references derived from Contains (From == Parent) and PartOf (To
	/// == Parent) links.
	pub Rows: Vec<ContainerRef>,
}
/// Alias: `Children` is the derived Members view.
pub type Children = Members;
impl Members {
	/// Derives the member view of one parent from the canonical link rows
	/// (unique, link order).
	pub fn Of(Parent: &str, Links: &[LinkRow]) -> Self {
		let mut Rows: Vec<ContainerRef> = Vec::new();
		let mut Push = |Candidate: ContainerRef| {
			if !Rows.contains(&Candidate) {
				Rows.push(Candidate);
			}
		};
		for Link in Links {
			match Link.Relation {
				RelationKind::Enum::Contains if Link.From == Parent => {
					Push(ContainerRef::Resolved(Link.To.clone(), String::new()))
				},
				RelationKind::Enum::PartOf if Link.To == Parent => {
					Push(ContainerRef::Resolved(
						Link.From.clone(),
						String::new(),
					))
				},
				_ => {},
			}
		}
		Self { Parent: Parent.to_string(), Rows }
	}
	/// Number of members.
	pub fn Len(&self) -> usize { self.Rows.len() }
	/// Whether the view has no members.
	pub fn Is_Empty(&self) -> bool { self.Rows.is_empty() }
	/// Whether the given entity identity is a member.
	pub fn Contains(&self, EntityID: &str) -> bool {
		self.Rows.iter().any(|Each| Each.EntityID() == Some(EntityID))
	}
	/// Validates every member reference.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Parent.trim().is_empty() {
			return Err(String::from(
				"members: parent identity must not be empty",
			));
		}
		for Each in &self.Rows {
			Each.Validate()?;
		}
		Ok(())
	}
}

/// Typed Container graph: containers, links, acyclic Contains/PartOf and
/// derived views.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContainerGraph {
	/// Every container reference in the graph.
	pub Containers: Vec<ContainerRef>,
	/// Every canonical link row in the graph.
	pub Links: Vec<LinkRow>,
}
impl ContainerGraph {
	/// Builds an empty graph.
	pub fn New() -> Self { Self::default() }
	/// Derived Members view of one parent (single graph source: Contains/PartOf
	/// links).
	pub fn Members_Of(&self, Parent: &str) -> Members {
		Members::Of(Parent, &self.Links)
	}
	/// Derived Children view of one parent (same as Members_Of).
	pub fn Children_Of(&self, Parent: &str) -> Members {
		self.Members_Of(Parent)
	}
	/// Whether the containment subgraph (Contains/PartOf) is acyclic
	/// (well-founded).
	pub fn Is_Acyclic(&self) -> bool {
		let mut Adjacent: std::collections::BTreeMap<&str, Vec<&str>> =
			std::collections::BTreeMap::new();
		for Link in &self.Links {
			match Link.Relation {
				RelationKind::Enum::Contains => {
					Adjacent
						.entry(Link.From.as_str())
						.or_default()
						.push(Link.To.as_str())
				},
				RelationKind::Enum::PartOf => {
					Adjacent
						.entry(Link.To.as_str())
						.or_default()
						.push(Link.From.as_str())
				},
				_ => {},
			}
		}
		fn Visit<'a>(
			Node: &'a str,
			Adjacent: &std::collections::BTreeMap<&'a str, Vec<&'a str>>,
			State: &mut std::collections::BTreeMap<&'a str, u8>,
		) -> bool {
			match State.get(Node).copied().unwrap_or(0) {
				1 => return false,
				2 => return true,
				_ => {},
			}
			State.insert(Node, 1);
			if let Some(Next) = Adjacent.get(Node) {
				for Each in Next {
					if !Visit(*Each, Adjacent, State) {
						return false;
					}
				}
			}
			State.insert(Node, 2);
			true
		}
		let Keys: Vec<&str> = Adjacent.keys().copied().collect();
		let mut State: std::collections::BTreeMap<&str, u8> =
			std::collections::BTreeMap::new();
		for Node in Keys {
			if !Visit(Node, &Adjacent, &mut State) {
				return false;
			}
		}
		true
	}
	/// Validates references, endpoint integrity, acyclic containment and link
	/// bodies.
	pub fn Validate(&self) -> Result<(), String> {
		let mut Resolved: std::collections::BTreeSet<&str> =
			std::collections::BTreeSet::new();
		for Each in &self.Containers {
			Each.Validate()?;
			if let Some(ID) = Each.EntityID() {
				if !Resolved.insert(ID) {
					return Err(format!(
						"container-graph: duplicate container `{ID}`"
					));
				}
			}
		}
		for Link in &self.Links {
			if Link.From.trim().is_empty() || Link.To.trim().is_empty() {
				return Err(String::from(
					"container-graph: link endpoints must not be empty",
				));
			}
			if !Resolved.is_empty()
				&& (!Resolved.contains(Link.From.as_str())
					|| !Resolved.contains(Link.To.as_str()))
			{
				return Err(format!(
					"container-graph: link `{}` -> `{}` has a missing endpoint",
					Link.From, Link.To
				));
			}
		}
		if !self.Is_Acyclic() {
			return Err(String::from(
				"container-graph: Contains/PartOf must be acyclic",
			));
		}
		Ok(())
	}
	/// Number of links in the graph.
	pub fn Len(&self) -> usize { self.Links.len() }
	/// Whether the graph carries no links.
	pub fn Is_Empty(&self) -> bool { self.Links.is_empty() }
}

/// Container kind marker: `Nest = Container<ContainerKind>` is the universal
/// generic container row.
pub mod ContainerFields {
	/// Generic container body fields (no stored child list; members derive from
	/// links).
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
		/// Container kind label.
		pub Kind: String,
		/// Container label.
		pub Label: String,
	}
}
/// Alias: `ContainerBody` is the generic container body row.
pub type ContainerBody = ContainerFields::Struct;
crate::Define_Container_Kind!(
	ContainerKind,
	"Container",
	ContainerFields::Struct
);
/// Nest alias: `Nest = Container<ContainerKind>`.
pub type Nest = crate::Container<ContainerKind>;

/// Entity sum: Container/Notice | Link | Facet | Channel | Placeholder | Atom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entity<Row = Nest> {
	/// Container/Notice row (default generic Nest row; specialize Row for typed
	/// subjects).
	Container(Row),
	/// Typed relation link body.
	Link(LinkRow),
	/// Canonical facet row.
	Facet(crate::Facet),
	/// Channel notice row.
	Channel(crate::ChannelNotice),
	/// Typed placeholder row.
	Placeholder(crate::Placeholder),
	/// Primitive atom.
	Atom(Atom),
}
impl<Row> Entity<Row> {
	/// Closed entity kind of this carrier value.
	pub fn Kind_Of(&self) -> EntityKind::Enum {
		match self {
			Entity::Container(_) => EntityKind::Enum::Container,
			Entity::Link(_) => EntityKind::Enum::Link,
			Entity::Facet(_) => EntityKind::Enum::Facet,
			Entity::Channel(_) => EntityKind::Enum::Channel,
			Entity::Placeholder(_) => EntityKind::Enum::Placeholder,
			Entity::Atom(_) => EntityKind::Enum::Atom,
		}
	}
}

/// Universe subject kind: `Universe = Container<UniverseSubject>` root algebra.
pub mod UniverseFields {
	use super::{ContainerGraph, ContainerRef, SortKind};
	/// Root algebra fields: carrier sorts, graph, schema, mechanisms,
	/// connectors, projections, boundaries, store and members.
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
		/// Carrier sorts held by the universe.
		pub CarrierSorts: Vec<SortKind::Enum>,
		/// Canonical Container/Link graph of the universe.
		pub Graph: ContainerGraph,
		/// Schema rows held by the universe.
		pub Schema: Vec<ContainerRef>,
		/// Mechanism rows held by the universe.
		pub Mechanisms: Vec<ContainerRef>,
		/// Connector rows held by the universe.
		pub Connectors: Vec<ContainerRef>,
		/// Projection rows held by the universe.
		pub Projections: Vec<ContainerRef>,
		/// Boundary rows held by the universe.
		pub Boundaries: Vec<ContainerRef>,
		/// Store rows held by the universe.
		pub Store: Vec<ContainerRef>,
		/// Member references; the universe root excludes itself from this set.
		pub Members: Vec<ContainerRef>,
	}
}
/// Validates the Universe body: unique sorts, valid graph and unique members.
pub fn Validate_Universe(Body: &UniverseFields::Struct) -> Result<(), String> {
	let mut Sorts: std::collections::BTreeSet<SortKind::Enum> =
		std::collections::BTreeSet::new();
	for Each in &Body.CarrierSorts {
		if !Sorts.insert(*Each) {
			return Err(format!(
				"universe: duplicate carrier sort `{}`",
				Each.As_Str()
			));
		}
	}
	Body.Graph.Validate()?;
	let mut Seen: std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();
	for Each in Body
		.Members
		.iter()
		.chain(Body.Schema.iter())
		.chain(Body.Mechanisms.iter())
		.chain(Body.Connectors.iter())
		.chain(Body.Projections.iter())
		.chain(Body.Boundaries.iter())
		.chain(Body.Store.iter())
	{
		Each.Validate()?;
		if let Some(ID) = Each.EntityID() {
			if !Seen.insert(ID.to_string()) {
				return Err(format!("universe: duplicate member `{ID}`"));
			}
		}
	}
	Ok(())
}
crate::Define_Container_Kind!(
	UniverseSubject,
	"Universe",
	UniverseFields::Struct,
	Validate_Universe
);
/// Universe root alias: `Universe = Container<UniverseSubject>`.
pub type Universe = crate::Container<UniverseSubject>;
impl crate::Container<UniverseSubject> {
	/// Validates that the universe excludes itself from its member set and
	/// holds valid members.
	pub fn Validate_Membership(&self) -> Result<(), String> {
		for Each in &self.Body.Members {
			if let Some(ID) = Each.EntityID() {
				if ID == self.NoticeID {
					return Err(format!(
						"universe `{}`: must exclude itself from its member set",
						self.NoticeID
					));
				}
			}
		}
		Ok(())
	}
	/// Whether the universe excludes itself from its member set.
	pub fn Excludes_Self(&self) -> bool { self.Validate_Membership().is_ok() }
	/// Number of carrier sorts held by the universe.
	pub fn Sort_Count(&self) -> usize { self.Body.CarrierSorts.len() }
}

/// Carrier<S: Sort>: typed semantic carrier wrapper for sort S.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carrier<S: Sort> {
	/// The sort's concrete carrier value.
	pub Value: S::Value,
	Marker: std::marker::PhantomData<fn() -> S>,
}
impl<S: Sort> Default for Carrier<S>
where
	S::Value: Default,
{
	fn default() -> Self {
		Self { Value: S::Value::default(), Marker: std::marker::PhantomData }
	}
}
impl<S: Sort> Carrier<S> {
	/// Builds one carrier value for sort S.
	pub fn New(Value: S::Value) -> Self {
		Self { Value, Marker: std::marker::PhantomData }
	}
	/// Borrows the carrier value.
	pub fn Value_Of(&self) -> &S::Value { &self.Value }
	/// Consumes the carrier into its value.
	pub fn Into_Value(self) -> S::Value { self.Value }
	/// Canonical sort label.
	pub fn Sort_Name(&self) -> &'static str { S::Name }
	/// Stratification level of the sort.
	pub fn Sort_Level(&self) -> u8 { S::Level }
}

/// Schema sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SchemaSort;
impl Sort for SchemaSort {
	const Name: &'static str = "Schema";
	const Level: u8 = 0;
	type Value = SchemaFields::Struct;
}
/// Value sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ValueSort;
impl Sort for ValueSort {
	const Name: &'static str = "Value";
	const Level: u8 = 0;
	type Value = Atom;
}
/// Entity sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EntitySort;
impl Sort for EntitySort {
	const Name: &'static str = "Entity";
	const Level: u8 = 1;
	type Value = Entity;
}
/// Ref sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RefSort;
impl Sort for RefSort {
	const Name: &'static str = "Ref";
	const Level: u8 = 2;
	type Value = ContainerRef;
}
/// Graph sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GraphSort;
impl Sort for GraphSort {
	const Name: &'static str = "Graph";
	const Level: u8 = 3;
	type Value = ContainerGraph;
}
/// Quantity sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuantitySort;
impl Sort for QuantitySort {
	const Name: &'static str = "Quantity";
	const Level: u8 = 0;
	type Value = crate::ContainerMeasure;
}
/// Operation sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OperationSort;
impl Sort for OperationSort {
	const Name: &'static str = "Operation";
	const Level: u8 = 2;
	type Value = OperationFields::Struct;
}
/// Effect sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EffectSort;
impl Sort for EffectSort {
	const Name: &'static str = "Effect";
	const Level: u8 = 2;
	type Value = EffectFields::Struct;
}
/// Process sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProcessSort;
impl Sort for ProcessSort {
	const Name: &'static str = "Process";
	const Level: u8 = 3;
	type Value = ProcessFields::Struct;
}
/// Universe sort marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UniverseSort;
impl Sort for UniverseSort {
	const Name: &'static str = "Universe";
	const Level: u8 = 4;
	type Value = Universe;
}
/// Entity carrier alias: `Carrier<EntitySort>`.
pub type EntityCarrier = Carrier<EntitySort>;
impl From<Entity> for Carrier<EntitySort> {
	fn from(Value: Entity) -> Self { Carrier::New(Value) }
}
impl From<Carrier<EntitySort>> for Entity {
	fn from(Carrier: Carrier<EntitySort>) -> Self { Carrier.Value }
}

// Closed node-kind family of the universal contract graph.
crate::Define_Closed_Module!(
	NodeKind,
	Default = Type,
	Type,
	Value,
	Operation,
	State,
	Effect,
	Policy,
	Derivation,
	Gate,
	Measurement,
	Provenance,
	Version,
	Profile,
	SurfaceBoundary,
	Process
);
