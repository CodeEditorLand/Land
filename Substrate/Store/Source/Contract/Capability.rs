//! # LibraryStore::Contract::Capability: what a composition can provide, and whether it compiles in
//!
//! ## Contract
//!
//! - `Capability` rows MUST record provider, `Compiled` (absence compiled out
//!   vs runtime-gated), cfg feature name, and forbidden tokens.
//! - Rows MUST be declared through `Family!` (`Projection: "capabilities"`); a
//!   capability without id or provider, or `Compiled: true` without a feature,
//!   MUST be refused.
//!
//! ## Limits
//!
//! - A capability absent from a composition MUST be absent from the compiled
//!   artefact, not skipped at runtime.
//! - Generated cfg flags, route tables and compile manifest derive from it.

Family! {

	Capability,

	Schema: "Land.Knowledge.Capability/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Capability::Const,

	Title: "Capabilities",

	Projection: "capabilities",

	Field {
		ID: String,

		Provided_By: String,

		Compiled: bool,

		Feature: String,

		/// The source tree this capability owns (empty when none).
		#[serde(default)]
		Tree: String,

		Tokens: Vec<String>,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl::Fn(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Provided_By.is_empty() {
			return Err(format!(
				"a capability needs an id and a provider (got `{}` / `{}`)",

				Each.ID, Each.Provided_By
			));
		}

		if Each.Compiled && Each.Feature.is_empty() {
			return Err(format!(
				"capability `{}` is Compiled but has no cfg feature",

				Each.ID
			));
		}

		if Each.Compiled && Each.Tokens.is_empty() {
			return Err(format!(
				"compiled capability `{}` needs tokens",

				Each.ID
			));
		}

		Ok(())
	},

	Message: "every capability has an id and provider; a compiled capability has a feature name and tokens",
}

#[path = "Capability/Defaults_Decl.rs"]
pub mod Defaults_Decl;

#[path = "Capability/Derive.rs"]
pub mod Derive;

#[path = "Capability/ID_Of.rs"]
pub mod ID_Of;

#[path = "Capability/Add_Token.rs"]
pub mod Add_Token;

#[path = "Capability/Tokens_Of.rs"]
pub mod Tokens_Of;

