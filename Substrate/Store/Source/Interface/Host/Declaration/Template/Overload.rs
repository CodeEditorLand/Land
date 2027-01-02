//! # LibraryStore::Interface::Host::Declaration::Template::Overload: derive another host's template from one template's ports: keep the ports, take the given bindings and implementation, mark `Overload` until admitted

/// Derive another host's template from one template's ports: the new host
/// keeps the port list, takes the given bindings and implementation, and is
/// marked `Overload` until admitted.
pub fn Fn(
	One: &Type,

	Host: &str,

	Bindings: &[String],

	Implementation: &str,
) -> Type {
	let mut Out = Type {
		Bindings: Bindings.to_vec(),

		Contract: One.Contract.clone(),

		Digest: String::new(),

		Host: String::from(Host),

		ID: ID_Of::Fn(Host, &One.Contract),

		Implementation: String::from(Implementation),

		Ports: One.Ports.clone(),

		State: String::from("Overload"),
	};

	Out.Digest = Digest_For::Fn(&Out);

	Out
}

use super::*;
