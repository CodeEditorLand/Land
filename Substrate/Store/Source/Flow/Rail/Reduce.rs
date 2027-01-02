//! # LibraryStore::Flow::Rail::Reduce: the pure reducer: rails and touches from capabilities, compositions, routes and the active composition

/// The pure reducer: rails and touches from capabilities, compositions, routes
/// and the active composition. Idempotent: only rails whose state changed
/// produce a touch.
pub fn Fn(
	Capabilities: &[crate::Contract::Capability::Type],

	Compositions: &[crate::Contract::Composition::Type],

	Routes: &[crate::Contract::Route::Type],

	Active: &str,

	Existing: &[Type],
) -> Result<(Vec<Type>, Vec<Touch>), String> {
	let Composition = Compositions
		.iter()
		.find(|Each| Each.ID == Active)
		.ok_or_else(|| format!("composition `{Active}` is absent"))?;

	let mut Desired: Vec<Type> = Vec::new();

	for Capability in Capabilities {
		let Present = crate::Contract::Composition::Provides_Capability::Fn(
			Composition,
			Capability,
		);

		Desired.push(Rail_Of::Fn(
			&format!("Capability/{}", Capability.ID),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	for Route in Routes {
		let Present = crate::Contract::Composition::Provides_With::Fn(
			Capabilities,
			Composition,
			&Route.Capability,
		) && Route.State != "Refused";

		Desired.push(Rail_Of::Fn(
			&format!("Route/{}", Route.Command),
			if Present { "On" } else { "Off" },
			0,
		));
	}

	let mut Rails: Vec<Type> = Vec::new();

	let mut Touches: Vec<Touch> = Vec::new();

	// The rails already in the store, by id: the loop below asks for the same
	// id once per desired rail, so an indexed lookup replaces a scan of the
	// whole table for each one.
	let Existing_By_ID: BBTreeMap<&str, &Type> =
		Existing.iter().map(|Each| (Each.ID.as_str(), Each)).collect();

	for mut One in Desired {
		let Previous = Existing_By_ID.get(One.ID.as_str());

		let Changed = match Previous {
			Some(Before) => Before.State != One.State,

			None => true,
		};

		let Seq = match Previous {
			Some(Before) if !Changed => Before.Seq,

			Some(Before) => Before.Seq + 1,

			None => 1,
		};

		One.Seq = Seq;

		One.Digest = Operational::Seal::Digest::Fn(&[&One.ID, &One.State]);

		if Changed {
			Touches.push(Touch {
				By: String::from("Rail::Reduce"),

				Event: String::from(if Previous.is_none() {
					"Born"
				} else {
					"Changed"
				}),

				Rail: One.ID.clone(),

				Seq,

				State: One.State.clone(),
			});
		}

		Rails.push(One);
	}

	Ok((Rails, Touches))
}

use super::*;
