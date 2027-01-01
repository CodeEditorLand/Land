//! # Carrier::Ontology::Relations: TypeRelation markers, typed relation rows and TypeLink<R>
//!
//! ## Contract
//!
//! - `TypeRelation::Enum` is the canonical closed type-relation taxonomy: the
//!   core `RelationKind::Enum` alias (one closed relation family, no parallel
//!   taxonomy).
//! - `TypeRelation` re-exports the canonical core relation markers: IsA,
//!   InstanceOf, DerivedFrom, EmanatesFrom, Contains, PartOf, TransformsInto,
//!   DependsOn, EquivalentTo, Opposes, References, RefersTo, Issues, Describes,
//!   StoredIn, Notifies + existing
//!   Owns/Derives/Encodes/Routes/Guards/Verifies/Projects/Implements/Migrates/
//!   Profiles/ Versions/Measures/Hosts/Runs/Supports/Provides/Requires/MapsTo/
//!   Generates/Checks/Resolves.
//! - `TypeLink<R> = Link<R>` and `TypeEdge<R> = Link<R>`; a realized link is a
//!   `Container<RelationSubject<R>>` whose `RelationRow::Struct` resolves
//!   Source/Target to existing TypeID/NoticeID identities (L7: no null target).
//! - `TypeRelationRow::Struct` is the typed descriptor-relation row `{ Source,
//!   Target, Relation, Label, Role, Cardinality, Required }`; no stringly map.
//!
//! ## Limits
//!
//! - Declaration and row construction only; resolution and acyclicity
//!   validation live in `Validation`.

/// Canonical type-relation family: re-exported core markers and the closed
/// relation enum.
pub mod TypeRelation {
	pub use crate::{
		Checks,
		Contains,
		DependsOn,
		DerivedFrom,
		Describes,
		EmanatesFrom,
		EquivalentTo,
		Generates,
		Hosts,
		Implements,
		InstanceOf,
		IsA,
		Issues,
		MapsTo,
		Notifies,
		Opposes,
		PartOf,
		Provides,
		References,
		RefersTo,
		RelationKind::Enum,
		Requires,
		Resolves,
		Runs,
		StoredIn,
		Supports,
		TransformsInto,
	};

	/// Inverse of a type relation when one exists (Contains/PartOf,
	/// Issues/Describes, References/RefersTo).
	pub const fn Inverse(Value: Enum) -> Option<Enum> {
		match Value {
			Enum::Contains => Some(Enum::PartOf),

			Enum::PartOf => Some(Enum::Contains),

			Enum::Issues => Some(Enum::Describes),

			Enum::Describes => Some(Enum::Issues),

			Enum::References => Some(Enum::RefersTo),

			Enum::RefersTo => Some(Enum::References),

			Enum::Generates => Some(Enum::DerivedFrom),

			Enum::DerivedFrom => Some(Enum::Generates),

			_ => None,
		}
	}

	/// Whether the relation is a type-hierarchy relation
	/// (IsA/InstanceOf/DerivedFrom/EquivalentTo).
	pub const fn Is_Type_Hierarchy(Value: Enum) -> bool {
		matches!(
			Value,
			Enum::IsA
				| Enum::InstanceOf
				| Enum::DerivedFrom
				| Enum::EquivalentTo
		)
	}

	/// Whether the relation is a containment relation (Contains/PartOf).
	pub const fn Is_Containment(Value: Enum) -> bool {
		matches!(Value, Enum::Contains | Enum::PartOf)
	}
}

/// Typed descriptor-relation row: one outgoing relation of a `TypeDescriptor`.
pub mod TypeRelationRow {
	/// One typed relation row `{ Source, Target, Relation, Label, Role,
	/// Cardinality, Required }`.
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
		/// Source TypeID (the owning descriptor).
		pub Source: super::super::Identity::TypeID,

		/// Target TypeID (must resolve to an existing TypeID/NoticeID).
		pub Target: super::super::Identity::TypeID,

		/// Closed type relation.
		pub Relation: super::TypeRelation::Enum,

		/// Optional canonical relation label.
		pub Label: String,

		/// Role the target plays for the source.
		pub Role: super::super::Classification::TypeRole::Enum,

		/// Cardinality bound (0 = unbounded).
		pub Cardinality: u32,

		/// Whether the relation is required.
		pub Required: bool,
	}

	impl Struct {
		/// Builds one typed relation row with default
		/// role/cardinality/requirement.
		pub fn New(
			Source: super::super::Identity::TypeID,
			Target: super::super::Identity::TypeID,
			Relation: super::TypeRelation::Enum,
			Label: String,
		) -> Self {
			Self { Source, Target, Relation, Label, ..Self::default() }
		}

		/// Validates this relation row through the Ontology validation owner.
		pub fn Validate(&self) -> Result<(), String> {
			super::super::Validation::Validate_Relation_Row(self)
		}
	}
}

/// Canonical typed type-relation link: `TypeLink<R> = Link<R>`.
pub type TypeLink<R> = crate::Link<R>;

/// Canonical alias: `TypeEdge<R>` is `TypeLink<R>`.
pub type TypeEdge<R> = TypeLink<R>;

/// Canonical link row body alias (`RelationRow::Struct { From, To, Relation,
/// Label }`).
pub type TypeLinkRow = crate::RelationRow::Struct;
