//! # Hosted::Derivation::Drift::Finding::Kind: one closed drift finding class

/// One closed class of drift finding.
#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	Serialize,
	Deserialize,
)]
pub enum Enum {
	StaleInput,

	MissingInput,

	ExtraInput,

	StaleOutput,

	MissingOutput,

	ExtraOutput,

	StaleRows,

	MissingRows,

	ExtraRows,

	FindingError,

	CertificateProblem,

	CertificateDrift,
}

pub mod As_Str;

pub mod ImplDisplay;

use serde::{Deserialize, Serialize};
