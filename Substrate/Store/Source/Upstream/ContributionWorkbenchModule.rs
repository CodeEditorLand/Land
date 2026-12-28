//! # LibraryStore::Upstream::ContributionWorkbenchModule: the workbench module import graph
//!
//! ## Contract
//!
//! - `ContributionWorkbenchModule` rows MUST record one module of the workbench
//!   import graph: `Module`, `ReachableIn` (the entry modules that reach it)
//!   and `ImportedBy` (the modules that import it).
//! - The row key MUST be `Module`.
//! - A row without a module MUST be refused.

Family! {

	ContributionWorkbenchModule,

	Schema: "Land.Knowledge.ContributionWorkbenchModule/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionWorkbenchModule::Const,

	Title: "ContributionWorkbenchModules",

	Projection: "contributionWorkbenchModules",

	Key_Mode: Summary,

	Field {
		/// The module path (`vs/...`).
		Module: String,

		/// The workbench entries that reach the module.
		#[serde(default)]
		ReachableIn: Vec<String>,

		/// The modules that import this module.
		#[serde(default)]
		ImportedBy: Vec<String>,
	},

	Key: |Each: &Type| Each.Module.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Module.is_empty() {
			return Err(String::from(
				"a workbench module contribution needs a module",
			));
		}

		Ok(())
	},

	Message: "every workbench module contribution names its module and importers",
}

use std::path::Path;

use Tabular::Storage::Table;
