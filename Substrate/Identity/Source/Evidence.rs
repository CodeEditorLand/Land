//! # Identity::Evidence: the readable values a digest was taken from
//!
//! ## Contract
//!
//! - `IdentityEvidence`: the readable values a capture read: `Snapshot`,
//!   `Configuration` and `Lock`, each optional.
//! - `MUST` keep an absent domain as `None` rather than an empty value
//!   (mechanism: `Option` fields).
//! - Refuses a digest in place of a value and a timestamp (mechanism: field
//!   types are readable structs and `Option`; there is no time field).
//!
//! ## Limits
//!
//! - Does not guarantee any value is present; each `Option` may be `None`.
//! - Does not re-derive or verify a digest; the evidence is returned beside the
//!   record.
//! - Does not record the checkout path; the lockfile path is the only path it
//!   carries.
//!
//! Because: a digest answers "which" and not "what", so the readable values
//! are kept for a consumer that needs one field without re-running capture.

/// The readable values one capture was derived from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdentityEvidence {
	/// The working tree the revision digest was taken over, when it was read.
	pub Snapshot: Option<super::Snapshot::IdentitySnapshotRow>,

	/// The compilation parameters the configuration digest was taken over,
	/// when they were read.
	pub Configuration: Option<super::Configuration::IdentityConfigurationRow>,

	/// The lockfile path the inventory declared, or none when no lockfile
	/// was found.
	pub Lock: Option<String>,
}

// Carrier subject Kind for one identity evidence row.
Carrier::Define_Container_Kind!(
	EvidenceKind,
	"IdentityEvidence",
	IdentityEvidence
);

/// Canonical Container row carrying one identity evidence row as its Body.
pub type EvidenceContainer = Carrier::Container<EvidenceKind>;

/// Canonical Item-role alias for one identity evidence row Container row.
pub type EvidenceNotice = Carrier::Notice<EvidenceKind>;

impl IdentityEvidence {
	/// Wraps one identity evidence row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> EvidenceContainer {
		EvidenceContainer::From_Body(NoticeID.into(), self.clone())
	}
}

use serde::{Deserialize, Serialize};
