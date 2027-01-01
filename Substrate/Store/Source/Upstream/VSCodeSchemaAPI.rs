//! # LibraryStore::Upstream::VSCodeSchemaAPI: exported `vscode.d.ts` API functions
//!
//! ## Contract
//!
//! - `VSCodeSchemaAPI` rows MUST record one exported API function row: its
//!   declaration `Index`, `Namespace`, `Name`, `Params` and `Returns`.
//! - The row key MUST be `{Index:05}` so overload order is preserved.
//! - A row without a namespace or name MUST be refused.
//!
//! ## Limits
//!
//! - Sorted by `(Namespace, Name)` with source order preserved within overloads
//!   by the producer.

/// One parameter of an exported API function.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeSchemaAPIParam {
	pub Name: String,

	pub Type: String,

	pub Optional: bool,
}

Family! {

	VSCodeSchemaAPI,

	Schema: "Land.Knowledge.VSCodeSchemaAPI/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeSchemaAPI::Const,

	Title: "VSCodeSchemaAPIs",

	Projection: "vscodeSchemaAPIs",

	Key_Mode: Summary,

	Field {
		/// Zero-based declaration index in `(Namespace, Name)` order.
		Index: u32,

		Namespace: String,

		Name: String,

		#[serde(default)]
		Params: Vec<VSCodeSchemaAPIParam>,

		#[serde(default)]
		Returns: String,
	},

	Key: |Each: &Type| format!("{:05}", Each.Index),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Namespace.is_empty() || Each.Name.is_empty() {
			return Err(String::from(
				"a schema API row needs a namespace and name",
			));
		}

		Ok(())
	},

	Message: "every schema API row names its index, namespace, name, parameters and return",
}

use std::path::Path;

use Tabular::Storage::Table;
