//! # LibraryStore::Upstream::Constant: the upstream exported constants Land mirrors
//!
//! ## Contract
//!
//! - `Constant` rows MUST record one reflected string constant: `Name`,
//!   `Value`, `Family` (the pointer file suffix) and `Origin`
//!   (`<Relative>:<line>` of the declaring initializer).
//! - The row key MUST be `Name@Family@Origin`: one symbol may be declared in
//!   more than one upstream module and each declaration is its own row.
//! - A row without a name, value, family or origin MUST be refused.

Family! {

	Constant,

	Schema: "Land.Knowledge.Constant/dev",

	Table: Tabular::Storage::Table::Upstream::Constant::Const,

	Title: "Constants",

	Projection: "constants",

	Key_Mode: Summary,

	Field {
		/// The constant name (e.g. `FOLDER_SETTINGS_PATH`).
		Name: String,

		/// The resolved string value.
		Value: String,

		/// The pointer's file suffix the constant comes from.
		Family: String,

		/// The upstream origin: `<Relative>:<line>`.
		Origin: String,
	},

	Key: |Each: &Type| format!(
		"{}@{}@{}",

		Each.Name, Each.Family, Each.Origin
	),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty()

			|| Each.Value.is_empty()

			|| Each.Family.is_empty()

			|| Each.Origin.is_empty()

		{
			return Err(String::from(
				"a reflected constant needs a name, value, family and origin",
			));
		}

		Ok(())
	},

	Message: "every reflected constant names its value, family and origin",
}

use std::path::Path;

use Tabular::Storage::Table;
