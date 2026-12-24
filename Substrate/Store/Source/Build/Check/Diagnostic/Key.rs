//! # LibraryStore::Build::Check::Diagnostic::Key: the diagnostic key

use super::*;

impl Struct {
	pub fn Key(&self) -> String { format!("{}@{}", self.Check, self.Subject) }
}
