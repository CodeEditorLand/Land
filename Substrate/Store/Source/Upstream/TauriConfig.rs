//! # LibraryStore::Upstream::TauriConfig: Mountain's Tauri configuration reflected as rows
//!
//! ## Contract
//!
//! - `TauriConfig` rows MUST record one configuration entry: `Key` (the dotted
//!   path), `Value` (scalar text or compact JSON text of a container), `Kind`
//!   (`string`, `number`, `bool`, `null`, `array` or `object`) and `Origin`
//!   (`Element/Mountain/tauri.conf.json#<Key>`, the config file plus the row
//!   key).
//! - The row key MUST be `Key`.
//! - A row without a key, kind or origin MUST be refused.

Family! {

	TauriConfig,

	Schema: "Land.Knowledge.TauriConfig/dev",

	Table: Tabular::Storage::Table::Upstream::TauriConfig::Const,

	Title: "TauriConfiguration",

	Projection: "tauriConfig",

	Key_Mode: Summary,

	Field {
		/// The dotted path of the entry (e.g. `bundle.icon[0]`).
		Key: String,

		/// The scalar text or compact JSON text of the entry.
		Value: String,

		/// The value kind: `string`, `number`, `bool`, `null`, `array` or `object`.
		Kind: String,

		/// The upstream origin: `Element/Mountain/tauri.conf.json#<Key>`.
		Origin: String,
	},

	Key: |Each: &Type| Each.Key.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Key.is_empty() || Each.Kind.is_empty() || Each.Origin.is_empty() {
			return Err(String::from(
				"a Tauri configuration row needs a key, kind and origin",
			));
		}

		Ok(())
	},

	Message: "every Tauri configuration row names its key, kind and origin",
}

use std::path::Path;

use Tabular::Storage::Table;
