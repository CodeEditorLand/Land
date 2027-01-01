//! # Carrier::RelationModel: closed relation family, relation markers, Link<R>/Edge<R> and relation row body
//!
//! ## Contract
//!
//! - `RelationKind::Enum` is the one closed relation family (graph,
//!   containment, process and ontology relations); `Relation` is the trait
//!   every marker implements with its closed value.
//! - `RelationSubject<R>` is the Kind of a Link row; `Link<R> =
//!   Container<RelationSubject<R>>` and `Edge<R> = Link<R>`;
//!   `RelationRow::Struct { From, To, Relation, Label }` is the Link body.
//! - Markers: Owns, Derives, Encodes, Routes, Guards, Verifies, Projects,
//!   Implements, Contains, Migrates, Profiles, Versions, Measures, Hosts, Runs,
//!   Supports, PartOf, Provides, Requires, MapsTo, Generates, Checks, Resolves,
//!   RefersTo, Issues, Describes, StoredIn, Notifies, IsA, InstanceOf,
//!   DerivedFrom, EmanatesFrom, TransformsInto, DependsOn, EquivalentTo,
//!   Opposes, References.
//! - `Link<R>::New(From, To, Label)` builds one typed relation row with the
//!   marker's relation.
//! - Contains/PartOf links are the only nesting source; Members/Children views
//!   derive from them.
//!
//! ## Limits
//!
//! - Declaration and typed row construction only; resolution and acyclicity
//!   checks live in `ContainerGraph` and the owning Elements.

// Closed relation family.
crate::Define_Closed_Module!(
	RelationKind,

	Default = Owns,

	Owns,

	Derives,

	Encodes,

	Routes,

	Guards,

	Verifies,

	Projects,

	Implements,

	Contains,

	Migrates,

	Profiles,

	Versions,

	Measures,

	Hosts,

	Runs,

	Supports,

	PartOf,

	Provides,

	Requires,

	MapsTo,

	Generates,

	Checks,

	Resolves,

	RefersTo,

	Issues,

	Describes,

	StoredIn,

	Notifies,

	IsA,

	InstanceOf,

	DerivedFrom,

	EmanatesFrom,

	TransformsInto,

	DependsOn,

	EquivalentTo,

	Opposes,

	References
);

impl RelationKind::Enum {

	/// Whether the relation is a containment relation (Contains or PartOf).
	pub const fn Is_Containment(self) -> bool {
		matches!(self, Self::Contains | Self::PartOf)
	}
}

/// A typed relation marker.
pub trait Relation: 'static {

	/// The closed relation of this marker.
	const Relation: RelationKind::Enum;
}

/// Declares one closed relation marker struct.
macro_rules! Define_Relation {

	($Name:ident, $Relation:ident) => {
		/// Closed relation marker.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;

		impl Relation for $Name {
			const Relation: RelationKind::Enum = RelationKind::Enum::$Relation;
		}
	};
}

Define_Relation!(Owns, Owns);

Define_Relation!(Derives, Derives);

Define_Relation!(Encodes, Encodes);

Define_Relation!(Routes, Routes);

Define_Relation!(Guards, Guards);

Define_Relation!(Verifies, Verifies);

Define_Relation!(Projects, Projects);

Define_Relation!(Implements, Implements);

Define_Relation!(Contains, Contains);

Define_Relation!(Migrates, Migrates);

Define_Relation!(Profiles, Profiles);

Define_Relation!(Versions, Versions);

Define_Relation!(Measures, Measures);

Define_Relation!(Hosts, Hosts);

Define_Relation!(Runs, Runs);

Define_Relation!(Supports, Supports);

Define_Relation!(PartOf, PartOf);

Define_Relation!(Provides, Provides);

Define_Relation!(Requires, Requires);

Define_Relation!(MapsTo, MapsTo);

Define_Relation!(Generates, Generates);

Define_Relation!(Checks, Checks);

Define_Relation!(Resolves, Resolves);

Define_Relation!(RefersTo, RefersTo);

Define_Relation!(Issues, Issues);

Define_Relation!(Describes, Describes);

Define_Relation!(StoredIn, StoredIn);

Define_Relation!(Notifies, Notifies);

Define_Relation!(IsA, IsA);

Define_Relation!(InstanceOf, InstanceOf);

Define_Relation!(DerivedFrom, DerivedFrom);

Define_Relation!(EmanatesFrom, EmanatesFrom);

Define_Relation!(TransformsInto, TransformsInto);

Define_Relation!(DependsOn, DependsOn);

Define_Relation!(EquivalentTo, EquivalentTo);

Define_Relation!(Opposes, Opposes);

Define_Relation!(References, References);

/// The typed relation edge row (canonical Link body).
pub mod RelationRow {
	/// One typed relation edge row.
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
		/// Source node identity.
		pub From: String,
		/// Destination node identity.
		pub To: String,
		/// Relation label.
		pub Relation: super::RelationKind::Enum,
		/// Optional typed relation label.
		pub Label: String,
	}
}
/// Canonical generic Link row body alias.
pub type LinkRow = RelationRow::Struct;

/// Relation Kind marker parameterized by relation marker R.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationSubject<R> {
	Marker: std::marker::PhantomData<fn() -> R>,
}
impl<R> Default for RelationSubject<R> {
	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}
impl<R: Relation> crate::Kind for RelationSubject<R> {
	type Body = RelationRow::Struct;
	type Status = crate::NoticeStatus::Enum;
	type Authority = String;
	type Rule = crate::RuleFields;
	type Origin = crate::OriginFields;
	type Measure = crate::ContainerMeasure;
	type Context = crate::ContextFields;
	type Link = crate::LinkFields;
	type Ability = crate::AbilityFields;
	type View = crate::ViewFields;
	type Store = crate::StoreFields;
	type Layout = crate::LayoutFields;
	type Wire = crate::WireFields;
	type Shape = crate::ShapeFields;
	type Channel = crate::Channel;
	type Facets = crate::NoFacets;
	const Name: &'static str = "Relation";
}
/// Canonical typed relation join: `Link<R>` is the Container row for relation
/// marker `R`.
pub type Link<R> = crate::Container<RelationSubject<R>>;
/// Canonical alias: `Edge<R>` is `Link<R>`.
pub type Edge<R> = Link<R>;
/// Contains relation link alias.
pub type ContainsLink = Link<Contains>;
/// PartOf relation link alias.
pub type PartOfLink = Link<PartOf>;

impl<R: Relation> Link<R> {
	/// Builds one typed link row with the marker's relation fixed by `R`.
	pub fn New(From: String, To: String, Label: String) -> Self {
		let ID = format!("{From}->{To}");
		Self::From_Body(
			ID,
			RelationRow::Struct { From, To, Relation: R::Relation, Label },
		)
	}
	/// Source identity of the link.
	pub fn Source(&self) -> &str { &self.Body.From }
	/// Destination identity of the link.
	pub fn Target(&self) -> &str { &self.Body.To }
	/// Closed relation of the link.
	pub fn Relation_Of(&self) -> RelationKind::Enum { self.Body.Relation }
	/// Builds one link per source identity targeting the same destination;
	/// pre-sized, no intermediates.
	pub fn Many(From: &[String], To: &str, Label: &str) -> Vec<Self> {
		let mut Out: Vec<Self> = Vec::with_capacity(From.len());
		for Each in From {
			Out.push(Self::New(
				Each.clone(),
				To.to_string(),
				Label.to_string(),
			));
		}
		Out
	}
	/// Builds one link per destination identity from the same source;
	/// pre-sized, no intermediates.
	pub fn Many_To(From: &str, To: &[String], Label: &str) -> Vec<Self> {
		let mut Out: Vec<Self> = Vec::with_capacity(To.len());
		for Each in To {
			Out.push(Self::New(
				From.to_string(),
				Each.clone(),
				Label.to_string(),
			));
		}
		Out
	}
}
impl<R: Relation> std::ops::Deref for Link<R> {
	type Target = RelationRow::Struct;
	fn deref(&self) -> &Self::Target { &self.Body }
}
impl<R: Relation> std::ops::DerefMut for Link<R> {
	fn deref_mut(&mut self) -> &mut Self::Target { &mut self.Body }
}
