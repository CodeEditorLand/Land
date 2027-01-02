//! # LibraryStore::Upstream::LifecyclePhase: VS Code's `LifecyclePhase` enum reflected as rows
//!
//! ## Contract
//!
//! - `LifecyclePhase` rows MUST record one enum member: `Name`, `Value` (the
//!   numeric enum value) and `Origin`
//!   (`vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`).
//! - The row key MUST be `<Value zero-padded>@<Name>` so `Read` returns the
//!   members in declaration (numeric) order.
//! - A row without a name or origin MUST be refused.

Family! {

	LifecyclePhase,

	Schema: "Land.Knowledge.LifecyclePhase/dev",

	Table: Tabular::Storage::Table::Upstream::LifecyclePhase::Const,

	Title: "LifecyclePhases",

	Projection: "lifecyclePhase",

	Key_Mode: Summary,

	Field {
		/// The enum member name (e.g. `Starting`).
		Name: String,

		/// The numeric enum value declared upstream.
		Value: u32,

		/// The upstream origin: `vs/workbench/services/lifecycle/common/lifecycle.ts#LifecyclePhase.<Name>`.
		Origin: String,
	},

	Key: |Each: &Type| format!("{:010}@{}", Each.Value, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() || Each.Origin.is_empty() {
			return Err(String::from(
				"a lifecycle phase needs a name and origin",
			));
		}

		Ok(())
	},

	Message: "every lifecycle phase names its value and origin",
}

use std::path::Path;

use Tabular::Storage::Table;
