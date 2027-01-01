//! # LibraryStore::Build::Manifest: the expected contents of a composition's compiled binary
//!
//! ## Contract
//!
//! - `Manifest` rows MUST record per composition the derived `Included` items
//!   and `Forbidden` tokens; `Scan_Binary` MUST measure a built binary against
//!   the forbidden list in Rust with no external tool.
//! - A manifest without a composition MUST be refused at write; a forbidden
//!   token found in the binary MUST be named, never summarised away.
//!
//! ## Limits
//!
//! - The manifest is the expected side; `Scan_Binary` proves the build honoured
//!   absence.
//! - No external scanner.

Family! {

	Manifest,

	Schema: "Land.Knowledge.Manifest/dev",

	Table: Tabular::Storage::Table::Contract::Fact::Manifest::Const,

	Title: "Manifests",

	Projection: "manifests",

	Field {
		Composition: String,

		Included: Vec<String>,

		Forbidden: Vec<String>,
	},

	Key: |Each: &Type| Each.Composition.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Composition.is_empty() {
			return Err(String::from("a manifest needs a composition"));
		}

		Ok(())
	},

	Message: "every manifest names its composition, included and forbidden tokens",
}

pub mod Clean;

pub mod Derive;

pub mod Scan_Binary;

pub mod Scan_Token;

pub mod Verify;

pub mod Derive_From_Rails;

/// The measured comparison of a built binary against an expected manifest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
	pub Composition: String,

	pub Binary_Bytes: u64,

	pub Forbidden_Hits: Vec<String>,

	pub Missing_Included: Vec<String>,

	pub Missing_Tokens: Vec<String>,
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
