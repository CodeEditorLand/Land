//! # LibraryStore::Inventory::S2::Family::Sequence::Digest_For: SHA-256 over the sequence's identity, path, steps and region

/// SHA-256 over the sequence's identity, path, steps and region.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Path,
		&Each.Steps.join(";"),
		&Each.Region,
	])
}

use super::*;
