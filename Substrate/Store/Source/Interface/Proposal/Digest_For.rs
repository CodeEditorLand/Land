//! # LibraryStore::Interface::Proposal::Digest_For

use super::*;

/// SHA-256 over the proposal's canonical text.
pub fn Fn(Each:&Type) -> String {
	Composite::Foundation::Seal::Digest_Of::Fn(&Each.Text)
}
