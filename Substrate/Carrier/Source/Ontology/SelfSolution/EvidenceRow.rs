//! # Carrier::Ontology::SelfSolution::EvidenceRow: typed evidence rows
//!
//! ## Contract
//!
//! - EvidenceFamily is a closed family: Source, Descriptor, Realization,
//!   Projection, Digest, Gate, Validator, Test, Relation, Coverage,
//!   Fulfillment, Placeholder.
//! - Evidence = Container<EvidenceKind> carries EvidenceID, Family, Subject,
//!   Reference, Digest, Weight (ContainerWeight) and Valid. Evidence_ID(Family,
//!   Subject) is the single deterministic identity constructor.
//! - Every evidence row carries a non-empty Subject, Reference and Digest and a
//!   positive ContainerWeight; invalid evidence never backs a holding
//!   certificate.
//!
//! ## Limits
//!
//! - Evidence row only; certificate composition lives in CertificateRow and
//!   Register.

crate::Define_Closed_Module!(
	EvidenceFamily,
	Default = Source,
	Source,
	Descriptor,
	Realization,
	Projection,
	Digest,
	Gate,
	Validator,
	Test,
	Relation,
	Coverage,
	Fulfillment,
	Placeholder
);

/// Typed body row of one Evidence Container.
pub mod EvidenceRow {
	/// One evidence row.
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
		/// Stable evidence identity.
		pub EvidenceID: String,

		/// Closed evidence family.
		pub Family: super::EvidenceFamily::Enum,

		/// Evidence subject identity.
		pub Subject: String,

		/// Source reference path or row identity.
		pub Reference: String,

		/// Content digest of the evidence.
		pub Digest: String,

		/// Portable Container weight.
		pub Weight: crate::ContainerWeight,

		/// Whether the evidence is valid.
		pub Valid: bool,
	}
}

crate::Define_Container_Kind!(
	EvidenceKind,
	"Evidence",
	EvidenceRow::Struct,
	super::Validation::Validate_Evidence_Body
);

/// Canonical evidence row: Evidence = Container<EvidenceKind>.
pub type Evidence = crate::Container<EvidenceKind>;

/// Deterministic evidence identity over its closed family and subject.
pub fn Evidence_ID(Family: EvidenceFamily::Enum, Subject: &str) -> String {
	format!("Evidence:{}:{}", Family.As_Str(), Subject)
}

impl Evidence {
	/// Builds one evidence row with its deterministic identity.
	pub fn New(
		Family: EvidenceFamily::Enum,
		Subject: &str,
		Reference: &str,
		Digest: &str,
		Weight: crate::ContainerWeight,
		Valid: bool,
	) -> Self {
		let ID = Evidence_ID(Family, Subject);

		Self::From_Body(
			ID.clone(),
			EvidenceRow::Struct {
				EvidenceID: ID,
				Family,
				Subject: Subject.to_string(),
				Reference: Reference.to_string(),
				Digest: Digest.to_string(),
				Weight,
				Valid,
			},
		)
	}
}
