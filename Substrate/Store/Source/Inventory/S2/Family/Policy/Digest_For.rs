//! # LibraryStore::Inventory::S2::Family::Policy::Digest_For: SHA-256 over the policy's rail, cell and state

/// SHA-256 over the policy's rail, cell and state.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[&Each.Rail, &Each.Cell, &Each.State])
}

use super::*;
