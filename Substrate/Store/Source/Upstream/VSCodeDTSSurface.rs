//! # LibraryStore::Upstream::VSCodeDTSSurface: exported `vscode.d.ts` namespace surface members
//!
//! ## Contract
//!
//! - `VSCodeDTSSurface` rows MUST record one exported `vscode.d.ts` namespace
//!   surface member: its source `Index`, `Namespace`, `Name`, declaration
//!   `Kind` and leading `Documentation`.
//! - The row key MUST be `{Index:05}` so source order and duplicate pairs are
//!   preserved.
//! - A row without a namespace or name MUST be refused.
//!
//! ## Limits
//!
//! - Declaration kind and raw JSDoc only; counts live in `VSCodeDTS`.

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

		/// Declaration kind (`function`, `property`, `variable`, `event`,
		/// `interface`, `class`, `enum`, `type`, `namespace` or `other`).
		#[serde(default)]
		Kind: String,

		/// Raw leading `/** ... */` JSDoc block, or empty when none.
		#[serde(default)]
		Documentation: String,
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
