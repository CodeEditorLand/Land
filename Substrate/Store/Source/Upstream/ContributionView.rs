//! # LibraryStore::Upstream::ContributionView: source-declared views
//!
//! ## Contract
//!
//! - `ContributionView` rows MUST record one view declared in the pinned VS
//!   Code source: `ID`, `Module` and `Line`.
//! - The row key MUST be `ID@Module@Line`.
//! - A row without an id or module MUST be refused.

Family! {

	ContributionView,

	Schema: "Land.Knowledge.ContributionView/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionView::Const,

	Title: "ContributionViews",

	Projection: "contributionViews",

	Key_Mode: Summary,

	Field {
		/// The view id.
		ID: String,

		/// The declaring module (`vs/...`).
		Module: String,

		/// The declaring line.
		Line: u32,
	},

	Key: |Each: &Type| format!("{}@{}@{}", Each.ID, Each.Module, Each.Line),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Module.is_empty() {
			return Err(String::from(
				"a view contribution needs an id and module",
			));
		}

		Ok(())
	},

	Message: "every view contribution names its id, module and line",
}

use std::path::Path;

use Tabular::Storage::Table;
