//! # LibraryStore::Upstream::ContributionConfigurationKey: source-declared configuration keys
//!
//! ## Contract
//!
//! - `ContributionConfigurationKey` rows MUST record one configuration key
//!   declared in the pinned VS Code source: `Key`, `Type`, `Module` and `Line`.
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
