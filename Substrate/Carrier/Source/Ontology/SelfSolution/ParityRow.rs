//! # Carrier::Ontology::SelfSolution::ParityRow: parity obligations and parity rows
//!
//! ## Contract
//!
//! - ParityObligation is one typed parity obligation derived from Realization
//!   rows: the canonical notice identity, the two realization identities, the
//!   closed relation, Required, Holds and a witness. Derive_Obligations derives
//!   the obligation list from the realization canonical sets (no
//!   hand-maintained parity table).
//! - Parity = Container<ParityKind> carries LeftRealization, RightRealization,
//!   ScopeID, the derived obligations, Passed/Total ContainerCount, Holds and
//!   CertificateID. Holds is exactly Total > 0 && Passed == Total.
//! - Parity between VS Code in Rust and VS Code in Node is a typed relation
//!   over the same canonical Notices; a missing canonical realization fails the
//!   obligation and refuses Holds.
//! - Obligation_Coverage projects the canonical ContainerCoverage measurement
//!   row.
//!
//! ## Limits
//!
//! - Parity rows only; certificates and register assembly live in
//!   CertificateRow/Register.

/// One typed parity obligation between two realizations over one canonical
/// notice identity.
pub mod ParityObligation {
	/// Typed parity obligation row.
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
		/// Stable obligation identity.
		pub ObligationID: String,

		/// Canonical notice identity both realizations must realize.
		pub Canonical: String,

		/// Left realization identity.
		pub Left: String,

		/// Right realization identity.
		pub Right: String,

		/// Closed relation kind carried by the obligation.
		pub Relation: crate::RelationKind::Enum,

		/// Whether the obligation is required for parity.
		pub Required: bool,

		/// Whether the obligation holds.
		pub Holds: bool,

		/// Witness or failure detail.
		pub Witness: String,
	}
}

/// Typed body row of one Parity Container.
pub mod ParityRow {
	/// One parity row.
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
		/// Stable parity identity.
		pub ParityID: String,

		/// Left realization identity.
		pub LeftRealization: String,

		/// Right realization identity.
		pub RightRealization: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Derived parity obligations.
		pub Obligations: Vec<super::ParityObligation::Struct>,

		/// Passed required obligations in Container units.
		pub Passed: crate::ContainerCount,

		/// Total required obligations in Container units.
		pub Total: crate::ContainerCount,

		/// Whether every required obligation holds.
		pub Holds: bool,

		/// Certificate identity proving the parity (empty until certified).
		pub CertificateID: String,
	}
}

crate::Define_Container_Kind!(
	ParityKind,
	"Parity",
	ParityRow::Struct,
	super::Validation::Validate_Parity_Body
);

/// Canonical parity row: Parity = Container<ParityKind>.
pub type Parity = crate::Container<ParityKind>;

impl Parity {
	/// Builds one parity row from derived obligations and computes
	/// Passed/Total/Holds.
	pub fn New(
		ParityID: &str,
		LeftRealization: &str,
		RightRealization: &str,
		ScopeID: &str,
		Obligations: Vec<super::ParityObligation::Struct>,
	) -> Self {
		let Total =
			Obligations.iter().filter(|Each| Each.Required).count() as u64;

		let Passed = Obligations
			.iter()
			.filter(|Each| Each.Required && Each.Holds)
			.count() as u64;

		let Holds = Total > 0 && Passed == Total;

		Self::From_Body(
			ParityID.to_string(),
			ParityRow::Struct {
				ParityID: ParityID.to_string(),
				LeftRealization: LeftRealization.to_string(),
				RightRealization: RightRealization.to_string(),
				ScopeID: ScopeID.to_string(),
				Obligations,
				Passed: crate::ContainerCount::New(Passed),
				Total: crate::ContainerCount::New(Total),
				Holds,
				CertificateID: String::new(),
			},
		)
	}

	/// Projects the canonical ContainerCoverage measurement row over required
	/// obligations.
	pub fn Obligation_Coverage(
		&self,
	) -> Result<crate::ContainerCoverage, String> {
		crate::New_Coverage(
			&format!("Parity:Coverage:{}", self.Id()),
			self.Body.Passed,
			self.Body.Total,
		)
		.map_err(|Why| Why.to_string())
	}
}

/// Derives parity obligations from the canonical notice sets of two
/// realizations.
pub fn Derive_Obligations(
	Left: &super::RealizationRow::Realization,
	Right: &super::RealizationRow::Realization,
	Relation: crate::RelationKind::Enum,
) -> Vec<ParityObligation::Struct> {
	let mut Canonicals: Vec<String> = Left.Body.Canonical.clone();

	Canonicals.sort();

	Canonicals.dedup();

	let mut Out: Vec<ParityObligation::Struct> = Vec::new();

	for Canonical in Canonicals {
		let Left_Has = Left.Realizes(&Canonical);

		let Right_Has = Right.Realizes(&Canonical);

		let Holds = Left_Has && Right_Has;

		let Witness = if Holds {
			format!(
				"{} and {} both realize {Canonical}",
				Left.Body.RealizationID, Right.Body.RealizationID
			)
		} else {
			format!(
				"{} or {} does not realize {Canonical}",
				Left.Body.RealizationID, Right.Body.RealizationID
			)
		};

		Out.push(ParityObligation::Struct {
			ObligationID: format!(
				"Parity:{}:{}:{}",
				Left.Body.RealizationID, Right.Body.RealizationID, Canonical
			),
			Canonical,
			Left: Left.Body.RealizationID.clone(),
			Right: Right.Body.RealizationID.clone(),
			Relation,
			Required: true,
			Holds,
			Witness,
		});
	}

	Out
}
