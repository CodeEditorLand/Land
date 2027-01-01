//! # LibraryStore::Upstream::VSCodeSchemaMethod: language-feature schema method signatures
//!
//! ## Contract
//!
//! - `VSCodeSchemaMethod` rows MUST record one schema method: its `Owner`
//!   (namespace `languages` or interface name), `Name`, `Params`, `Return`,
//!   `Signature` and `Targets`.
//! - The row key MUST be `Owner@Name`.
//! - A row without an owner or name MUST be refused.
//!
//! ## Limits
//!
//! - Declared from `extHost.api.impl.ts` and `languageFeatures.ts`; no hand
//!   rows.

/// One parameter of a schema method signature.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeSchemaParam {
	pub Name: String,

	pub Type: String,

	pub Optional: bool,

	pub Rest: bool,
}

Family! {

	VSCodeSchemaMethod,

	Schema: "Land.Knowledge.VSCodeSchemaMethod/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeSchemaMethod::Const,

	Title: "VSCodeSchemaMethods",

	Projection: "vscodeSchemaMethods",

	Key_Mode: Summary,

	Field {
		/// Namespace (`languages` or the interface name).
		Owner: String,

		/// Method name (`registerHoverProvider`).
		Name: String,

		#[serde(default)]
		Params: Vec<VSCodeSchemaParam>,

		#[serde(default)]
		Return: String,

		#[serde(default)]
		Signature: String,

		#[serde(default)]
		Targets: Vec<String>,
	},

	Key: |Each: &Type| format!("{}@{}", Each.Owner, Each.Name),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Owner.is_empty() || Each.Name.is_empty() {
			return Err(String::from("a schema method needs an owner and name"));
		}

		Ok(())
	},

	Message: "every schema method names its owner, name and typed signature",
}

use std::path::Path;

use Tabular::Storage::Table;
