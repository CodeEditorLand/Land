//! # LibraryStore::Interface::Host::Declaration::Template::Binding_For

/// The binding expression for one port, or `None` when the template has no
/// binding for it.
pub fn Fn<'a>(Each:&'a Type, Port:&str) -> Option<&'a str> {

	crate::Interface::Host::Dispersion::Provider::Binding_For::Fn(
		&Each.Bindings,

		Port,
	)
}

use super::*;
