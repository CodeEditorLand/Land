//! # LibraryStore::Upstream::VSCodeAPI: declared `vscode.d.ts` API signature rows
//!
//! ## Contract
//!
//! - `VSCodeAPI` rows MUST record one declared API signature row: `ID`,
//!   `Plane`, `Mechanism`, `Key`, `Method`, `Signature`, `Owner`, `Provider`,
//!   `Source`, `Status` and `Derivation`.
//! - The row key MUST be `ID`.
//! - A row without an id MUST be refused.
//!
//! ## Limits
//!
//! - Derived from the pinned `vscode.d.ts`; never a hand table.

Family! {

	VSCodeAPI,

	Schema: "Land.Knowledge.VSCodeAPI/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeAPI::Const,

	Title: "VSCodeAPIs",

	Projection: "vscodeAPIs",

	Key_Mode: Summary,

	Field {
		/// `RendererExtHost/vscode-api/<Key>`.
		ID: String,

		#[serde(default)]
		Plane: String,

		#[serde(default)]
		Mechanism: String,

		/// Dotted API key (`authentication.getAccounts`).
		Key: String,

		#[serde(default)]
		Method: String,

		/// Declared signature text.
		#[serde(default)]
		Signature: String,

		#[serde(default)]
		Owner: String,

		#[serde(default)]
		Provider: String,

		#[serde(default)]
		Source: String,

		#[serde(default)]
		Status: String,

		#[serde(default)]
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a vscode API row needs an id"));
		}

		Ok(())
	},

	Message: "every vscode API row names its id, key, plane, mechanism, signature and derivation",
}

use std::path::Path;

use Tabular::Storage::Table;
