//! # LibraryStore::Interface::Host::Dispersion::Provider::Bindings_Of: parse the provider's `Port=Expression` bindings into `(port, expression)` pairs, sorted by port

/// Parse the provider's `Port=Expression` bindings into `(port, expression)`
/// pairs, sorted by port.
pub fn Fn(Each: &Type) -> Result<Vec<(String, String)>, String> {
	let mut Out: Vec<(String, String)> = Vec::new();

	for Binding in &Each.Bindings {
		let Some((Port, Expr)) = Binding.split_once('=') else {
			return Err(format!(
				"host provider `{}` binding `{Binding}` is not Port=Expression",
				Each.ID
			));
		};

		Out.push((Port.trim().to_string(), Expr.trim().to_string()));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

use super::*;
