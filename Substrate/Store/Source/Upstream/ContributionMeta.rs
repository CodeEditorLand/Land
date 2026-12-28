//! # LibraryStore::Upstream::ContributionMeta: coverage metadata of the contribution fact
//!
//! ## Contract
//!
//! - `ContributionMeta` MUST hold one row keyed `Contribution`: `Schema`
//!   (`Land.VSCodeContributions/1`), `Scanned` and `Skipped` extension counts
//!   and `SkippedDirectories` (scanned directories without a readable
//!   manifest).
//! - A row without a schema MUST be refused.

Family! {

	ContributionMeta,

	Schema: "Land.Knowledge.ContributionMeta/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionMeta::Const,

	Title: "ContributionMeta",

	Projection: "contributionMeta",

	Key_Mode: Summary,

	Field {
		/// The contribution fact schema tag.
		Schema: String,

		/// The number of extension directories scanned.
		#[serde(default)]
		Scanned: u64,

		/// The number of extension directories skipped.
		#[serde(default)]
		Skipped: u64,

		/// The skipped extension directory names.
		#[serde(default)]
		SkippedDirectories: Vec<String>,
	},

	Key: |_Each: &Type| String::from("Contribution"),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Schema.is_empty() {
			return Err(String::from(
				"the contribution metadata needs a schema",
			));
		}

		Ok(())
	},

	Message: "the contribution metadata names its schema and coverage counts",
}

use std::path::Path;

use Tabular::Storage::Table;
