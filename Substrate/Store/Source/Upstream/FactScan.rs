//! # LibraryStore::Upstream::FactScan: scan coverage metadata of the last Rest fact pass
//!
//! ## Contract
//!
//! - `FactScan` rows MUST record the scan coverage `Rest Inspect Fact`
//!   published with the last committed fact generation: the `Matched` hits per
//!   `FactKind` id, the `Scanned` file count and the `Skipped` file count.
//! - The row key MUST be `Rest.Fact`.
//! - A row without a key MUST be refused.
//!
//! ## Limits
//!
//! - Coverage counts only; they are not a verdict (`Skipped > 0` names no
//!   cause). Replaces the staged `Element/Rest/Generated/Fact/meta.json`.

/// One `FactKind` match count of the scan.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct FactScanMatch {
	pub ID: String,

	pub Count: usize,
}

Family! {

	FactScan,

	Schema: "Land.Knowledge.FactScan/dev",

	Table: Tabular::Storage::Table::Upstream::FactScan::Const,

	Title: "FactScans",

	Projection: "factScan",

	Key_Mode: Summary,

	Field {
		/// Stable metadata key (`Rest.Fact`).
		Key: String,

		/// Hits per `FactKind` id, in the scan's deterministic order.
		#[serde(default)]
		Matched: Vec<FactScanMatch>,

		/// Files read, parsed and collected.
		Scanned: usize,

		/// Files skipped because the read or parse failed.
		Skipped: usize,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a fact scan row needs a key"));
		}

		Ok(())
	},

	Message: "every fact scan row names its key, matched kinds and coverage",
}

use std::path::Path;

use Tabular::Storage::Table;
