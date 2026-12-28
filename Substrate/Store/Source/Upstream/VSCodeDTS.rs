//! # LibraryStore::Upstream::VSCodeDTS: the `vscode.d.ts` inventory counts
//!
//! ## Contract
//!
//! - `VSCodeDTS` rows MUST record the `vscode.d.ts` inventory counts:
//!   `Namespaces`, `Declarations` and `Members`.
//! - The row key MUST be `vscode-dts`.
//! - A row with an empty key MUST be refused.
//!
//! ## Limits
//!
//! - The exported namespace surface pairs live in `VSCodeDTSSurface`.

Family! {

	VSCodeDTS,

	Schema: "Land.Knowledge.VSCodeDTS/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeDTS::Const,

	Title: "VSCodeDTSInventories",

	Projection: "vscodeDTSInventory",

	Key_Mode: Summary,

	Field {
		/// Stable key (`vscode-dts`).
		Key: String,

		/// Exported top-level namespace declarations.
		#[serde(default)]
		Namespaces: usize,

		/// Exported top-level non-namespace declarations.
		#[serde(default)]
		Declarations: usize,

		/// Exported declarations directly inside top-level namespaces.
		#[serde(default)]
		Members: usize,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() {
			return Err(String::from("a vscode dts inventory row needs a key"));
		}

		Ok(())
	},

	Message: "every vscode dts inventory row names its key and namespace/declaration/member counts",
}

use std::path::Path;

use Tabular::Storage::Table;
