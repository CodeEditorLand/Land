//! # LibraryStore::Interface::Host::Declaration::Template::Provider_For: derive a `HostProvider` row from a host template: same host id, contract, bindings and state, with the caller's requires, tokens and owner

/// Derive a `HostProvider` row from a host template: same host id, contract,
/// bindings and state, with the caller's requires, tokens and owner.
pub fn Fn(
	Template: &Type,

	Contract: &str,

	Requires: &[String],

	Tokens: &[String],

	Owner: &str,
) -> crate::Interface::Host::Dispersion::Provider::Type {
	let mut Out = crate::Interface::Host::Dispersion::Provider::Type {
		Bindings: Template.Bindings.clone(),

		Contract: String::from(Contract),

		Digest: String::new(),

		ID: Template.Host.clone(),

		Owner: String::from(Owner),

		Requires: Requires.to_vec(),

		State: match Template.State.as_str() {
			"Active" => String::from("Active"),

			_ => String::from("Retired"),
		},

		Tokens: Tokens.to_vec(),
	};

	Out.Digest =
		crate::Interface::Host::Dispersion::Provider::Digest_For::Fn(&Out);

	Out
}

use super::*;
