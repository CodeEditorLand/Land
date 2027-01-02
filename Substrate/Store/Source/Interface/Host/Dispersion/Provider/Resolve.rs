//! # LibraryStore::Interface::Host::Dispersion::Provider::Resolve: resolve one port against the active providers of a contract: exactly one active provider binds it, or the call refuses by name

/// Resolve one port against the active providers of a contract: exactly one
/// active provider binds it, or the call refuses by name.
pub fn Fn(
	Contract: &str,

	Port: &str,

	Providers: &[Type],
) -> Result<String, String> {
	Binding::Fn(Active::Fn(Contract, Providers)?, Port)
}

use super::*;
