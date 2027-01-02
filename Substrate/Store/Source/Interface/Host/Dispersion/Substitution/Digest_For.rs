//! # LibraryStore::Interface::Host::Dispersion::Substitution::Digest_For: SHA-256 over the substitution's identity, endpoints, state and verification

/// SHA-256 over the substitution's identity, endpoints, state and verification.
pub fn Fn(Each: &Type) -> String {
	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Contract,
		&Each.From,
		&Each.To,
		&Each.State,
		&Each.Verification,
	])
}

use super::*;
