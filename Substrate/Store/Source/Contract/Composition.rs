//! # LibraryStore::Contract::Composition: which capabilities a build composition provides
//!
//! ## Contract
//!
//! - `Composition` rows MUST list the capabilities and source-tree roots one
//!   composition provides; a root provides every capability whose `Tree` is
//!   that root by closure.
//! - Rows MUST be declared through `Family!` (`Projection: "compositions"`);
//!   validation MUST read `Capability`, refusing an unknown capability at write
//!   and reporting it by `Composition_Consistent`.
//! - A composition without an id MUST be refused at write; a row that does not
//!   decode MUST be reported with its key, never skipped.
//!
//! ## Limits
//!
//! - The selected composition is the single input to cfg generation, route
//!   tables and the compile manifest.
//! - Declaration only; no second capability list.

Family! {

	Composition,

	Schema: "Land.Knowledge.Composition/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Composition::Const,

	Title: "Compositions",

	Projection: "compositions",

	Field {
		ID: String,

		Capabilities: Vec<String>,

		/// Source-tree roots this composition provides (capability closure).
		#[serde(default)]
		Roots: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a composition needs an id"));
		}

		if Each.Capabilities.is_empty() && Each.Roots.is_empty() {
			return Err(format!(
				"composition `{}` names no capabilities and no roots",

				Each.ID
			));
		}

		let Known = S!(crate::Contract::Capability::Read(Store) |> Default);

		for Named in &Each.Capabilities {
			S!(Guard(
				Known.iter().any(|One| &One.ID == Named),

				format!(
					"composition `{}` names capability `{Named}` that \
					 does not exist",
					Each.ID
				)
			));
		}

		for Root in &Each.Roots {
			if Root.is_empty() {
				return Err(format!(
					"composition `{}` names an empty root",

					Each.ID
				));
			}
		}

		Ok(())
	},

	Message: "every composition has an id and capabilities or roots, and names existing capabilities",
}

#[path = "Composition/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Composition/Provides.rs"]
pub mod Provides;

#[path = "Composition/Provides_Capability.rs"]
pub mod Provides_Capability;

#[path = "Composition/Provides_With.rs"]
pub mod Provides_With;

