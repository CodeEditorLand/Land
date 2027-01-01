//! # LibraryStore::Upstream::VSCodeType: declared `vscode.d.ts` schema rows
//!
//! ## Contract
//!
//! - `VSCodeType` rows MUST record one declared `vscode.d.ts` schema row: `ID`,
//!   `Kind`, `Name`, `Module`, `Line`, `SourceSHA256`, `Side`, `Extends`,
//!   `Members`, `Holes` and `Derivation`.
//! - The row key MUST be `ID`.
//! - A row without an id MUST be refused.
//!
//! ## Limits
//!
//! - Mirrors the declared schema row shape (`Store::Contract::Schema::Type`);
//!   the rows carry names only today and stay forward-compatible with richer
//!   declarations.

/// One member of a declared type.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeTypeMember {
	pub Name: String,

	pub Kind: String,

	pub Signature: String,
}

/// One unresolved type hole of a declared type.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
#[serde(default)]
pub struct VSCodeTypeHole {
	pub Expected: String,

	pub Text: String,
}

Family! {

	VSCodeType,

	Schema: "Land.Knowledge.VSCodeType/dev",

	Table: Tabular::Storage::Table::Upstream::VSCodeType::Const,

	Title: "VSCodeTypes",

	Projection: "vscodeTypes",

	Key_Mode: Summary,

	Field {
		/// `module#Name`.
		ID: String,

		/// `interface` | `class` | `enum` | `type`.
		Kind: String,

		Name: String,

		Module: String,

		#[serde(default)]
		Line: Option<u32>,

		#[serde(default)]
		SourceSHA256: Option<String>,

		#[serde(default)]
		Side: String,

		#[serde(default)]
		Extends: Vec<String>,

		#[serde(default)]
		Members: Vec<VSCodeTypeMember>,

		#[serde(default)]
		Holes: Vec<VSCodeTypeHole>,

		#[serde(default)]
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() {
			return Err(String::from("a vscode type needs an id"));
		}

		Ok(())
	},

	Message: "every vscode type names its id, kind, name, module, members, holes and derivation",
}

use std::path::Path;

use Tabular::Storage::Table;
