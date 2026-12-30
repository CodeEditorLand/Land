//! # LibraryStore::Upstream::ContributionConfigurationKey: source-declared configuration keys
//!
//! ## Contract
//!
//! - `ContributionConfigurationKey` rows MUST record one configuration key
//!   declared in the selected upstream VS Code source: `Key`, `Type`,
//!   `Module`, `Line` and the resolved upstream `Symbol` expression when the
//!   key was computed from one (empty for a literal key).
//! - The row key MUST be `Key@Module@Line`: the same key may be declared by two
//!   modules and each declaration is its own row.
//! - A row without a key or module MUST be refused.

Family! {

	ContributionConfigurationKey,

	Schema: "Land.Knowledge.ContributionConfigurationKey/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionConfigurationKey::Const,

	Title: "ContributionConfigurationKeys",

	Projection: "contributionConfigurationKeys",

	Key_Mode: Summary,

	Field {
		/// The configuration key.
		Key: String,

		/// The declared type spelling, empty when unresolved.
		Type: String,

		/// The declaring module (`vs/...`).
		Module: String,

		/// The declaring line.
		Line: u32,

		/// The resolved upstream constant expression when the key was computed
		/// from one; empty for a literal key. Defaults empty so older rows
		/// remain readable.
		#[serde(default)]
		Symbol: String,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}",

		Each.Key, Each.Module, Each.Line
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() || Each.Module.is_empty() {
			return Err(String::from(
				"a configuration key contribution needs a key and module",
			));
		}

		Ok(())
	},

	Message: "every configuration key contribution names its key, module and line",
}

use std::path::Path;

use Tabular::Storage::Table;
