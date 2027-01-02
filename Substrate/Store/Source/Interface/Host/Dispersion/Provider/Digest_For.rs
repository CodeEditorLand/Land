//! # LibraryStore::Interface::Host::Dispersion::Provider::Digest_For: SHA-256 over the provider's identity, bindings, requirements and state

/// SHA-256 over the provider's identity, bindings, requirements and state.
pub fn Fn(Each: &Type) -> String {
	let mut Bindings = Each.Bindings.clone();

	Bindings.sort();

	let mut Requires = Each.Requires.clone();

	Requires.sort();

	let mut Tokens = Each.Tokens.clone();

	Tokens.sort();

	let Bindings = Bindings.join(";");

	let Requires = Requires.join(",");

	let Tokens = Tokens.join(",");

	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Contract,
		&Bindings,
		&Requires,
		&Tokens,
		&Each.Owner,
		&Each.State,
	])
}

use super::*;
