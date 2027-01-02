//! # LibraryStore::Lifecycle::Transition::Digest_For: SHA-256 over the transition's identity, endpoints and guard

/// SHA-256 over the transition's identity, endpoints and guard.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Surface,
		&Each.From,
		&Each.Event,
		&Each.To,
		&Each.Guard,
	])
}

use super::*;
