//! # LibraryStore::Interface::Host::Dispersion::Provider::Binding: the binding of one port on one provider, or a refusal naming the provider and the port

/// The binding of one port on one provider, or a refusal naming the provider
/// and the port.
pub fn Fn(Provider: &Type, Port: &str) -> Result<String, String> {
	for (Name, Expr) in Bindings_Of::Fn(Provider)? {
		if Name == Port {
			return Ok(Expr);
		}
	}

	Err(format!(
		"host provider `{}` has no binding for port `{Port}`",
		Provider.ID
	))
}

use super::*;
