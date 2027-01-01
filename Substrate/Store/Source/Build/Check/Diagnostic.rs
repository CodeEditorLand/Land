//! # LibraryStore::Build::Check::Diagnostic: one diagnostic produced by a check

/// One diagnostic produced by a check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckDiagnostic {
	pub Check: String,

	pub Subject: String,

	pub Severity: String,

	pub Message: String,

	pub Digest: String,
}

pub mod Key;

use super::*;
