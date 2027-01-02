//! # LibraryStore::Interface::Host::Declaration::Contract::Defaults_Decl: the declared host contract: one row naming the platform ports

/// The declared host contract: one row naming the platform ports.
pub(super) fn Fn() -> Vec<Type> {
	let Operations: Vec<String> =
		Ports::Const.iter().map(|Each| String::from(*Each)).collect();

	let mut Row = Type {
		Digest: String::new(),

		ID: String::from("Host/Contract"),

		Operations,

		Version: String::from("1"),
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
