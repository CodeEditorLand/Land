//! # LibraryStore::Interface::Reading::Digest_For

use super::*;

/// SHA-256 over the reading's canonical text.
pub fn Fn(Each:&Type) -> String {
	Composite::Foundation::Seal::Digest_Of::Fn(&Each.Text)
}
