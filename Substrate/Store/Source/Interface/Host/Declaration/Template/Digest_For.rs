//! # LibraryStore::Interface::Host::Declaration::Template::Digest_For: SHA-256 over the template's identity, contract, host, ports, bindings, implementation and state

/// SHA-256 over the template's identity, contract, host, ports, bindings,
/// implementation and state.
pub fn Fn(Each: &Type) -> String {
	let mut Bindings = Each.Bindings.clone();

	Bindings.sort();

	let Bindings = Bindings.join(";");

	Operational::Seal::Digest::Fn(&[
		&Each.ID,
		&Each.Contract,
		&Each.Host,
		&Each.Ports.join(","),
		&Bindings,
		&Each.Implementation,
		&Each.State,
	])
}

use super::*;
