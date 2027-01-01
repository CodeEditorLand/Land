//! # Carrier::Ontology::SelfSolution::CertificateRow: typed certificate rows
//!
//! ## Contract
//!
//! - CertificateFamily is a closed family: FixedPoint, Equivalence, Parity,
//!   Conformance, Coverage, Fulfillment, Exactness.
//! - Certificate = Container<CertificateKind> carries CertificateID, Kind,
//!   Subject, ScopeID, Digest, Holds, Issuer, Evidence identities and
//!   Provenance. Certificate_ID(Kind, Subject) is the single deterministic
//!   identity constructor.
//! - A certificate with Holds = true requires non-empty Evidence and
//!   Provenance; a failed or uncertified check never yields a holding
//!   certificate.
//! - Certificates are Information-family Container rows; they prove FixedPoint,
//!   Parity, Conformance, Equivalence, Coverage, Fulfillment and Exactness
//!   rows.
//!
//! ## Limits
//!
//! - Certificate row only; verification logic and register assembly live in
//!   Operation/Register.

crate::Define_Closed_Module!(
	CertificateFamily,
	Default = FixedPoint,
	FixedPoint,
	Equivalence,
	Parity,
	Conformance,
	Coverage,
	Fulfillment,
	Exactness
);

/// Typed body row of one Certificate Container.
pub mod CertificateRow {
	/// One certificate row.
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
		/// Stable certificate identity.
		pub CertificateID: String,

		/// Closed certificate family.
		pub Kind: super::CertificateFamily::Enum,

		/// Certified subject identity.
		pub Subject: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Content digest of the certified subject.
		pub Digest: String,

		/// Whether the certified claim holds.
		pub Holds: bool,

		/// Issuing owner.
		pub Issuer: String,

		/// Evidence identities backing the certificate.
		pub Evidence: Vec<String>,

		/// Provenance or method label.
		pub Provenance: String,
	}
}

crate::Define_Container_Kind!(
	CertificateKind,
	"Certificate",
	CertificateRow::Struct,
	super::Validation::Validate_Certificate_Body
);

/// Canonical certificate row: Certificate = Container<CertificateKind>.
pub type Certificate = crate::Container<CertificateKind>;

/// Deterministic certificate identity over its closed family and subject.
pub fn Certificate_ID(Kind: CertificateFamily::Enum, Subject: &str) -> String {
	format!("Certificate:{}:{}", Kind.As_Str(), Subject)
}

impl Certificate {
	/// Builds one certificate row with its deterministic identity.
	#[allow(clippy::too_many_arguments)]
	pub fn New(
		Kind: CertificateFamily::Enum,
		Subject: &str,
		ScopeID: &str,
		Digest: &str,
		Holds: bool,
		Issuer: &str,
		Evidence: Vec<String>,
		Provenance: &str,
	) -> Self {
		let ID = Certificate_ID(Kind, Subject);

		Self::From_Body(
			ID.clone(),
			CertificateRow::Struct {
				CertificateID: ID,
				Kind,
				Subject: Subject.to_string(),
				ScopeID: ScopeID.to_string(),
				Digest: Digest.to_string(),
				Holds,
				Issuer: Issuer.to_string(),
				Evidence,
				Provenance: Provenance.to_string(),
			},
		)
	}

	/// Whether the certificate holds with at least one evidence identity.
	pub fn Holds_With_Evidence(&self) -> bool {
		self.Body.Holds && !self.Body.Evidence.is_empty()
	}
}
