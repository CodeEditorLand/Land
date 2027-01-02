//! # LibraryStore::Interface::Reading::Digest_For: SHA-256 over the reading's canonical text

/// SHA-256 over the reading's canonical text.
pub fn Fn(Each: &Type) -> String {
	Composite::Foundation::Seal::Digest_Of::Fn(&Each.Text)
}

use super::*;
