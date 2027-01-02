//! # LibraryStore::Inventory::S2::Family::Link::Digest_For: SHA-256 over the link's endpoints and kind

/// SHA-256 over the link's endpoints and kind.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[&Each.From, &Each.To, &Each.Kind])
}

use super::*;
