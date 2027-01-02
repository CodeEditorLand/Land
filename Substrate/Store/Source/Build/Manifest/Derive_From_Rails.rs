//! # LibraryStore::Build::Manifest::Derive_From_Rails: derive a composition's expected manifest from **rail states** (On → included; Off → forbidden, plus the capability's tokens when it is

/// Derive a composition's expected manifest from **rail states** (On →
/// included; Off → forbidden, plus the capability's tokens when it is
/// Compiled).
pub fn Fn(
	Composition: &crate::Contract::Composition::Type,

	Rails: &[crate::Flow::Rail::Type],

	Capabilities: &[crate::Contract::Capability::Type],

	Routes: &[crate::Contract::Route::Type],
) -> Type {
	let mut Included: Vec<String> = Vec::new();

	let mut Forbidden: Vec<String> = Vec::new();

	// One lookup per rail, not one scan: the loop below asks for a capability
	// or a route by id once for every rail in the composition.
	let Capabilities_By_ID: BBTreeMap<
		&str,
		&crate::Contract::Capability::Type,
	> = Capabilities.iter().map(|Each| (Each.ID.as_str(), Each)).collect();

	let Routes_By_Command: BBTreeMap<&str, &crate::Contract::Route::Type> =
		Routes.iter().map(|Each| (Each.Command.as_str(), Each)).collect();

	for Rail in Rails {
		if let Some(ID) = Rail.ID.strip_prefix("Capability/") {
			if Rail.State == "On" {
				Included.push(format!("cap:{ID}"));
			} else if let Some(Capability) = Capabilities_By_ID.get(ID) {
				if Capability.Compiled {
					Forbidden.push(format!("cap:{ID}"));

					for Token in &Capability.Tokens {
						Forbidden.push(Token.clone());
					}
				}
			}
		} else if let Some(Command) = Rail.ID.strip_prefix("Route/") {
			let Route = Routes_By_Command.get(Command);

			if Rail.State == "On" {
				match Route {
					Some(Route) => {
						Included.push(format!(
							"route:{}|{}",
							Route.Command, Route.Handler
						))
					},

					None => Included.push(format!("route:{Command}")),
				}
			} else {
				Forbidden.push(Command.to_string());

				if let Some(Route) = Route {
					Forbidden.push(Route.Handler.clone());
				}
			}
		}
	}

	Included.sort();

	Included.dedup();

	Forbidden.sort();

	Forbidden.dedup();

	Type { Composition: Composition.ID.clone(), Forbidden, Included }
}

use super::*;
