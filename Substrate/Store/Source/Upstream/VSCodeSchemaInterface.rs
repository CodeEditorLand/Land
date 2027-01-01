//! # LibraryStore::Upstream::VSCodeSchemaInterface: language-feature schema interfaces
//!
//! ## Contract
//!
//! - `VSCodeSchemaInterface` rows MUST record one interface parsed from
//!   `languageFeatures.ts`: its `Name`, `Fields` (name, type, readonly) and the
//!   `Methods` names in source order.
//! - The row key MUST be `Name`.
//! - A row without a name MUST be refused.
//!
//! ## Limits
//!
//! - Interface method signatures live in `VSCodeSchemaMethod` rows owned by the
//!   interface name.

/// One readonly field of a schema interface.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeSchemaField {
	pub Name: String,

	pub Type: String,

	pub Readonly: bool,
}

Family! {

	VSCodeSchemaInterface,

	Schema: "Land.Knowledge.VSCodeSchemaInterface/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeSchemaInterface::Const,

	Title: "VSCodeSchemaInterfaces",

	Projection: "vscodeSchemaInterfaces",

	Key_Mode: Summary,

	Field {
		/// Interface name (`ILanguageFeaturesService`).
		Name: String,

		#[serde(default)]
		Fields: Vec<VSCodeSchemaField>,

		/// Method names of the interface, in source order.
		#[serde(default)]
		Methods: Vec<String>,
	},

	Key: |Each: &Type| Each.Name.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Name.is_empty() {
			return Err(String::from("a schema interface needs a name"));
		}

		Ok(())
	},

	Message: "every schema interface names its fields and method names",
}

use std::path::Path;

use Tabular::Storage::Table;
