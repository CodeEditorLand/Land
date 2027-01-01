//! # LibraryStore::Build::Check::Diagnostic::Key: the diagnostic key

impl CheckDiagnostic {

	pub fn Key(&self) -> String { format!("{}@{}", self.Check, self.Subject) }
}

use super::*;
