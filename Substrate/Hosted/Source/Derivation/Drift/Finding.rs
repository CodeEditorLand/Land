//! # Hosted::Derivation::Drift::Finding: one drift finding shape and its closed class vocabulary
//!
//! ## Contract
//!
//! - `Kind::Enum`: closed finding class (`StaleInput`, `MissingInput`,
//!   `ExtraInput`, `StaleOutput`, `MissingOutput`, `ExtraOutput`, `StaleRows`,
//!   `MissingRows`, `ExtraRows`, `FindingError`, `CertificateProblem`,
//!   `CertificateDrift`) with `As_Str` and `Display` leaves.
//! - `Struct { Kind, Subject, Detail, Regen }`: one stale, missing, extra or
//!   invalid drift item; every finding is error-severity and fails the gate.
//!   `New` builds one finding and `Display` renders `Detail`.
//!
//! ## Limits
//!
//! - Pure value shape; warnings stay in the derivation's own `Outcome.Findings`
//!   and are not drift findings.

/// One stale, missing, extra or invalid drift item. Every finding is
/// error-severity and fails the gate; warnings stay in the derivation's own
/// `Outcome.Findings` and are not drift findings.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Struct {
	/// Closed drift class.
	pub Kind: Kind,

	/// Repository-relative path, `Table#Key` row identity, certificate path or
	/// finding subject.
	pub Subject: String,

	/// Human-readable detail with recorded and current values and the exact
	/// regeneration command.
	pub Detail: String,

	/// Exact regeneration command for the owning generator.
	pub Regen: String,
}

pub mod ImplDisplay;

pub mod Kind;

pub mod New;

use serde::{Deserialize, Serialize};

use self::Kind::Enum as Kind;
