//! # LibraryStore::Build::Manifest::Derive: derive a composition's expected manifest from capabilities and routes

/// Derive a composition's expected manifest from capabilities and routes.
pub fn Fn(
	Composition: &crate::Contract::Composition::Type,

	Capabilities: &[crate::Contract::Capability::Type],

	Routes: &[crate::Contract::Route::Type],
) -> Type {
	let mut Included: Vec<String> = Vec::new();

	let mut Forbidden: Vec<String> = Vec::new();

	for Capability in Capabilities {
		let Present = crate::Contract::Composition::Provides_Capability::Fn(
			Composition,
			Capability,
		);

		if Present {
			Included.push(format!("cap:{}", Capability.ID));
		} else if Capability.Compiled {
			Forbidden.push(format!("cap:{}", Capability.ID));

			for Token in &Capability.Tokens {
				Forbidden.push(Token.clone());
			}
		}
	}

	for Route in Routes {
		if crate::Contract::Composition::Provides_With::Fn(
			Capabilities,
			Composition,
			&Route.Capability,
		) {
			Included.push(format!("route:{}|{}", Route.Command, Route.Handler));
		} else {
			Forbidden.push(Route.Command.clone());

			Forbidden.push(Route.Handler.clone());
		}
	}

	Included.sort();

	Included.dedup();

	Forbidden.sort();

	Forbidden.dedup();

	Type { Composition: Composition.ID.clone(), Forbidden, Included }
}

use super::*;
