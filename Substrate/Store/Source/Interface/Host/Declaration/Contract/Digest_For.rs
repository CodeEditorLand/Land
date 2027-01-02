//! # LibraryStore::Interface::Host::Declaration::Contract::Digest_For: SHA-256 over the contract's identity, version and sorted operations

/// SHA-256 over the contract's identity, version and sorted operations.
pub fn Fn(Each: &Type) -> String {
	let mut Operations = Each.Operations.clone();

	Operations.sort();

	let Operations = Operations.join(",");

	Operational::Seal::Digest::Fn(&[&Each.ID, &Each.Version, &Operations])
}

use super::*;
