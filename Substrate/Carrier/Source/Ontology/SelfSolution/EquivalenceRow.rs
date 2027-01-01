//! # Carrier::Ontology::SelfSolution::EquivalenceRow: typed equivalence relation rows
//!
//! ## Contract
//!
//! - Equivalence = Container<EquivalenceKind> is a typed equivalence/parity
//!   relation row between two canonical identities: Left, Right, closed
//!   RelationKind (EquivalentTo or MapsTo only), Holds, Witness, ScopeID and
//!   CertificateID.
//! - An equivalence with Holds = true declares a non-empty Witness; a relation
//!   outside EquivalentTo/MapsTo is refused (no informal parity claims, no
//!   untyped strings).
//! - Equivalence rows are the relation evidence behind FixedPoint, Parity and
//!   Conformance rows.
//!
//! ## Limits
//!
//! - Relation row only; parity obligations and conformance checks live in their
//!   sibling owners.

/// Typed body row of one Equivalence Container.
pub mod EquivalenceRow {
	/// One equivalence row.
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
		/// Stable equivalence identity.
		pub EquivalenceID: String,

		/// Left canonical identity.
		pub Left: String,

		/// Right canonical identity.
		pub Right: String,

		/// Closed relation kind (EquivalentTo or MapsTo only).
		pub Relation: crate::RelationKind::Enum,

		/// Whether the equivalence holds.
		pub Holds: bool,

		/// Witness or refusal detail.
		pub Witness: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Certificate identity proving the equivalence (empty until
		/// certified).
		pub CertificateID: String,
	}
}

crate::Define_Container_Kind!(
	EquivalenceKind,
	"Equivalence",
	EquivalenceRow::Struct,
	super::Validation::Validate_Equivalence_Body
);

/// Canonical equivalence row: Equivalence = Container<EquivalenceKind>.
pub type Equivalence = crate::Container<EquivalenceKind>;

impl Equivalence {
	/// Builds one equivalence row over a closed equivalence relation.
	pub fn New(
		EquivalenceID: &str,
		Left: &str,
		Right: &str,
		Relation: crate::RelationKind::Enum,
		Holds: bool,
		Witness: &str,
		ScopeID: &str,
	) -> Self {
		Self::From_Body(
			EquivalenceID.to_string(),
			EquivalenceRow::Struct {
				EquivalenceID: EquivalenceID.to_string(),
				Left: Left.to_string(),
				Right: Right.to_string(),
				Relation,
				Holds,
				Witness: Witness.to_string(),
				ScopeID: ScopeID.to_string(),
				CertificateID: String::new(),
			},
		)
	}

	/// Whether one relation is an allowed equivalence relation (EquivalentTo or
	/// MapsTo).
	pub fn Is_Equivalence_Relation(
		Relation: crate::RelationKind::Enum,
	) -> bool {
		matches!(
			Relation,
			crate::RelationKind::Enum::EquivalentTo
				| crate::RelationKind::Enum::MapsTo
		)
	}

	/// Whether the equivalence holds with a witness.
	pub fn Holds_With_Witness(&self) -> bool {
		self.Body.Holds && !self.Body.Witness.trim().is_empty()
	}
}
