//! # LibraryStore::Upstream::VSCodeDTSSurface: exported `vscode.d.ts` namespace surface pairs
//!
//! ## Contract
//!
//! - `VSCodeDTSSurface` rows MUST record one `(Namespace, Name)` surface pair
//!   of the exported `vscode.d.ts` namespaces: its source `Index`, `Namespace`
//!   and `Name`.
//! - The row key MUST be `{Index:05}` so source order and duplicate pairs are
//!   preserved.
//! - A row without a namespace or name MUST be refused.
//!
//! ## Limits
//!
//! - Pairs only; counts live in `VSCodeDTS`.

Family! {

	VSCodeDTSSurface,

	Schema: "Land.Knowledge.VSCodeDTSSurface/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeDTSSurface::Const,

	Title: "VSCodeDTSSurfaces",

	Projection: "vscodeDTSSurfaces",

	Key_Mode: Summary,

	Field {
		/// Zero-based source index of the pair.
		Index: u32,

		Namespace: String,

		Name: String,
	},

	Key: |Each: &Type| format!("{:05}", Each.Index),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Namespace.is_empty() || Each.Name.is_empty() {
			return Err(String::from(
				"a vscode dts surface row needs a namespace and name",
			));
		}

		Ok(())
	},

	Message: "every vscode dts surface row names its index, namespace and member name",
}

use std::path::Path;

use Tabular::Storage::Table;
