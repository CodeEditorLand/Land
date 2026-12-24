//! # LibraryStore::Contract::Feature: a capability as an Element-owned unit
//!
//! ## Contract
//!
//! - `Feature` rows `{ ID, Element, Capability, Reducer, Macro, Checks, Rails,
//!   Type }` MUST tie capability, reducer, macro and owned rails together.
//! - Validation MUST read `Capability`, `Reducer`, `Schema`, `Rail` and
//!   `Check`; a feature naming an absent row MUST be refused at write and
//!   reported by `Feature_Consistent`.
//! - A feature without an id, element or capability MUST be refused at write.
//!
//! ## Limits
//!
//! - Rows live in the store; implementation stays in the Element.
//! - The Console and gates read features; no second registry.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

Family! {

	Feature,

	Schema: "Land.Knowledge.Feature/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Feature::Const,

	Title: "Features",

	Projection: "features",

	Field {
		ID: String,

		Element: String,

		Capability: String,

		Reducer: String,

		Macro: String,

		Checks: Vec<String>,

		Rails: Vec<String>,

		#[serde(default)]
		Type: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Element.is_empty()

			|| Each.Capability.is_empty()

		{
			return Err(String::from(
				"a feature needs an id, an element and a capability",
			));
		}

		S!(Guard(
			crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Contract::Capability::Capability::Const, &Each.Capability),

			format!(
				"capability `{}` is absent",

				Each.Capability
			)
		));

		S!(Guard(
			crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Contract::Capability::Reducer::Const, &Each.Reducer),

			format!("reducer `{}` is absent", Each.Reducer)
		));

		if !Each.Type.is_empty()

			&& !crate::Foundation::Seal::Known(Store, Tabular::Storage::Table::Contract::Service::Schema::Const, &Each.Type)

		{
			return Err(format!(
				"feature type `{}` is not in Schema",

				Each.Type
			));
		}

		let Rails = S!(crate::Flow::Rail::Read(Store) |> Default);

		for Rail in &Each.Rails {
			S!(Guard(
				Rails.iter().any(|One| &One.ID == Rail),

				format!("feature rail `{Rail}` is absent")
			));
		}

		let Checks = S!(crate::Build::Check::Read(Store) |> Default);

		for Check in &Each.Checks {
			S!(Guard(
				Checks.iter().any(|One| &One.ID == Check),

				format!("feature check `{Check}` is absent")
			));
		}

		Ok(())
	},

	Message: "every feature names an existing capability, reducer, check and rail",
}

#[path = "Feature/Type_Aliases.rs"]
pub mod Type_Aliases;

#[path = "Feature/Derive.rs"]
pub mod Derive;

