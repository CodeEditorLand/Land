//! # LibraryStore::Interface::Host::Dispersion::Provider::Binding_For

/// The binding expression for one port in a `Port=Expression` list.
pub fn Fn<'a>(Bindings: &'a [String], Port: &str) -> Option<&'a str> {
	let Prefix = format!("{Port}=");

	Bindings.iter().find_map(|Binding| Binding.strip_prefix(&Prefix))
}

use super::*;
