//! # LibraryStore::Upstream::VSCodeProcessModel: upstream VS Code + Land process-model facts
//!
//! ## Contract
//! - `VSCodeProcessModel` rows record one reflected process-model fact: its
//!   source `Index`, `Role` (main/renderer/extension
//!   host/shared/utility/webview/external/ daemon), `Process` name, `Kind`,
//!   `Owner`, `Host`, `Entry` and `Source`.
//! - Rows are keyed `{Index:05}`; a row without Role or Process is refused.
//!
//! ## Limits
//! - Reflected facts only; Rest extraction and Maintain Codegen emission own
//!   the rows.

Family! {

	VSCodeProcessModel,

	Schema: "Land.Knowledge.VSCodeProcessModel/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeProcessModel::Const,

	Title: "VSCodeProcessModels",

	Projection: "vscodeProcessModels",

	Key_Mode: Summary,

	Field {
		/// Zero-based source index.
		Index: u32,

		Role: String,

		Process: String,

		Kind: String,

		Owner: String,

		Host: String,

		Entry: String,

		Source: String,
	},

	Key: |Each: &Type| format!("{:05}", Each.Index),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Role.is_empty() || Each.Process.is_empty() {
			return Err(String::from("a vscode process-model row needs a role and process"));
		}

		Ok(())
	},

	Message: "every vscode process-model row names its index, role, process, kind, owner, host, entry and source",
}

use std::path::Path;

use Tabular::Storage::Table;
