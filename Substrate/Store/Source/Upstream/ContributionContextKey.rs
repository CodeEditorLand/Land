//! # LibraryStore::Upstream::ContributionContextKey: source-declared context keys
//!
//! ## Contract
//!
//! - `ContributionContextKey` rows MUST record one context key declared in the
//!   pinned VS Code source: `ID`, `Module`, `Line` and `References`.
//! - The row key MUST be `ID`.
//! - A row without an id or module MUST be refused.

Family! {

	ContributionContextKey,

	Schema: "Land.Knowledge.ContributionContextKey/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionContextKey::Const,

	Title: "ContributionContextKeys",

	Projection: "contributionContextKeys",

	Key_Mode: Summary,

	Field {
		/// The context key id.
		ID: String,

		/// The declaring module (`vs/...`).
		Module: String,

		/// The declaring line.
		Line: u32,

		/// The number of references found.
		#[serde(default)]
		References: u32,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Module.is_empty() {
			return Err(String::from(
				"a context key contribution needs an id and module",
			));
		}

		Ok(())
	},

	Message: "every context key contribution names its id, module and references",
}

use std::path::Path;

use Tabular::Storage::Table;
