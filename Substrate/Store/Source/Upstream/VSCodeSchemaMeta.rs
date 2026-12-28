//! # LibraryStore::Upstream::VSCodeSchemaMeta: language-feature schema presence and counts
//!
//! ## Contract
//!
//! - `VSCodeSchemaMeta` rows MUST record the schema counts of the last
//!   published `VSCodeSchema*` families: interfaces, methods, API functions and
//!   declared types.
//! - The row key MUST be `schema`.
//! - A row with an empty key MUST be refused.
//!
//! ## Limits
//!
//! - Presence marker and counts only; the rows live in the `VSCodeSchema*`
//!   families.

Family! {

	VSCodeSchemaMeta,

	Schema: "Land.Knowledge.VSCodeSchemaMeta/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeSchemaMeta::Const,

	Title: "VSCodeSchemaMeta",

	Projection: "vscodeSchemaMeta",

	Key_Mode: Summary,

	Field {
		/// Stable key (`schema`).
		Key: String,

		#[serde(default)]
		Interfaces: usize,

		#[serde(default)]
		Methods: usize,

		#[serde(default)]
		API: usize,

		#[serde(default)]
		Types: usize,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a schema meta row needs a key"));
		}

		Ok(())
	},

	Message: "every schema meta row names its key and interface/method/API/type counts",
}

use std::path::Path;

use Tabular::Storage::Table;
