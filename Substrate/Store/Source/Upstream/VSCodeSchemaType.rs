//! # LibraryStore::Upstream::VSCodeSchemaType: `vscode.d.ts` declaration inventory names
//!
//! ## Contract
//!
//! - `VSCodeSchemaType` rows MUST record one declared type name of the
//!   language-feature schema inventory: its declaration `Index`, `Kind`
//!   (`interfaces`, `classes`, `enums`, `aliases`, `events`, `namespaces`,
//!   `variables`, `functions`) and `Name`.
//! - The row key MUST be `{Index:05}` so kind grouping and source order are
//!   preserved.
//! - A row without a kind or name MUST be refused.
//!
//! ## Limits
//!
//! - Names only; the full declaration rows live in `VSCodeType`.

Family! {

	VSCodeSchemaType,

	Schema: "Land.Knowledge.VSCodeSchemaType/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeSchemaType::Const,

	Title: "VSCodeSchemaTypes",

	Projection: "vscodeSchemaTypes",

	Key_Mode: Summary,

	Field {
		/// Zero-based declaration index in kind order.
		Index: u32,

		/// Inventory kind (`interfaces`, `classes`, `enums`, `aliases`,
		/// `events`, `namespaces`, `variables`, `functions`).
		Kind: String,

		Name: String,
	},

	Key: |Each: &Type| format!("{:05}", Each.Index),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Kind.is_empty() || Each.Name.is_empty() {
			return Err(String::from(
				"a schema type row needs a kind and name",
			));
		}

		Ok(())
	},

	Message: "every schema type row names its index, kind and type name",
}

use std::path::Path;

use Tabular::Storage::Table;
