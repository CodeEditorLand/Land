//! # LibraryStore::Build::Check::Run::Model::Composition: rails, subscriptions and manifests match their derivations
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: loads capabilities,
//!   compositions, routes, the active selection, rails, subscriptions and
//!   manifests once, indexes them by id, and reports `Rails_Current`,
//!   `Subscription_Consistent` and `Manifest_Consistent`.
//! - `MUST` refuse a read error of capabilities, compositions, routes or the
//!   selection (mechanism: `Result` with `?`).
//!
//! ## Limits
//!
//! - The rows are indexed once so each question is a B-tree lookup, not a
//!   whole-table scan.

/// Rails, subscriptions and manifests match their derivations.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {

	let mut Out:Vec<Diagnostic> = Vec::new();

	let Capabilities = crate::Contract::Capability::Read(Store)?;

	let Compositions = crate::Contract::Composition::Read(Store)?;

	let Routes = crate::Contract::Route::Read(Store)?;

	let Selection = crate::Contract::Selection::Active::Fn(Store)?;

	let Rails = S!(crate::Flow::Rail::Read(Store) |> Default);

	let Subscriptions =
		S!(crate::Projection::Subscription::Read(Store) |> Default);

	let Manifests = S!(crate::Build::Manifest::Read(Store) |> Default);

	// The checks below ask about rows by id, and each of those questions was a
	// pass over the whole table - so a check over n features and m rails cost
	// n times m. The rows are indexed once, here, and every question after this
	// is one lookup in a B+-tree.
	let Rails_By_ID:BBTreeMap<&str, &crate::Flow::Rail::Type> =
		Rails.iter().map(|Each| (Each.ID.as_str(), Each)).collect();

	let Compositions_By_ID:BBTreeMap<
		&str,

		&crate::Contract::Composition::Type,

	> = Compositions.iter().map(|Each| (Each.ID.as_str(), Each)).collect();

	let Manifests_By_Composition:BBTreeMap<
		&str,

		&crate::Build::Manifest::Type,

	> = Manifests
		.iter()
		.map(|Each| (Each.Composition.as_str(), Each))
		.collect();

	// A capability is subscribed when the `Cfg` consumer names its flag, and
	// the flag is derived from the capability, so the consumer is the key.
	let Subscribed:BBTreeMap<&str, ()> = Subscriptions
		.iter()
		.filter(|Each| Each.Consumer == "Cfg")
		.map(|Each| (Each.Detail.as_str(), ()))
		.collect();

	match crate::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		&Selection.Composition,

		&Rails,
	) {
		Ok((Expected, _)) => {
			for Each in &Expected {
				match Rails_By_ID.get(Each.ID.as_str()) {
					Some(Found) if Found.State == Each.State => {},

					Some(Found) => {
						Out.push(One(
							"Rails_Current",

							&Each.ID,

							"Error",

							&format!(
								"rail is `{}`, reducer says `{}`",

								Found.State, Each.State
							),
						))
					},

					None => {
						Out.push(One(
							"Rails_Current",

							&Each.ID,

							"Error",

							"rail is absent from the store",
						))
					},
				}
			}
		},

		Err(Why) => {
			Out.push(One(
				"Rails_Current",

				&Selection.Composition,

				"Error",

				&Why,
			))
		},
	}

	for Capability in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Rail = format!("Capability/{}", Capability.ID);

		if !Rails_By_ID.contains_key(Rail.as_str()) {
			Out.push(One(
				"Subscription_Consistent",

				&Rail,

				"Error",

				"rail is absent",
			));
		}

		let Flag = Compositional::Cfg::Capability::Capability_Name::Fn(
			&Capability.Feature,
		);

		if !Subscribed.contains_key(Flag.as_str()) {
			Out.push(One(
				"Subscription_Consistent",

				&Flag,

				"Error",

				"no Cfg subscription names this flag",
			));
		}
	}

	if let Some(Composition) =
		Compositions_By_ID.get(Selection.Composition.as_str())

	{
		match crate::Flow::Rail::Reduce::Fn(
			&Capabilities,

			&Compositions,

			&Routes,

			&Composition.ID,

			&[],
		) {
			Ok((Rails, _)) => {
				let Expected = crate::Build::Manifest::Derive_From_Rails::Fn(
					Composition,

					&Rails,

					&Capabilities,

					&Routes,
				);

				match Manifests_By_Composition.get(Composition.ID.as_str()) {
					Some(Found) if **Found == Expected => {},

					Some(_) => {
						Out.push(One(
							"Manifest_Consistent",

							&Composition.ID,

							"Error",

							"manifest differs from Derive_From_Rails",
						))
					},

					None => {
						Out.push(One(
							"Manifest_Consistent",

							&Composition.ID,

							"Error",

							"manifest is absent from the store",
						))
					},
				}
			},

			Err(Why) => {
				Out.push(One(
					"Manifest_Consistent",

					&Composition.ID,

					"Error",

					&Why,
				))
			},
		}
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
