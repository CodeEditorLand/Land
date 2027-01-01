//! # LibraryStore::Upstream::ContributionLanguage: built-in extension language declarations
//!
//! ## Contract
//!
//! - `ContributionLanguage` rows MUST record one built-in extension manifest's
//!   `contributes.languages` declaration: the owning `ExtensionID`, the
//!   language `Language` id and its `Aliases`, `Extensions` (with leading dot),
//!   `Filenames`, `FilenamePatterns` and `Mimetypes` in manifest order.
//! - The row key MUST be `<ExtensionID>/<Language>`.
//! - A row without an extension id or language id MUST be refused.
//! - These are the upstream language extension and MIME facts the Air MIME
//!   projection and every other language consumer derive from.
//!
//! ## Limits
//!
//! - Upstream facts only: classification policy (Hosted media types, Air-only
//!   source-language types and deliberate overrides) stays with the Air owner.

Family! {

	ContributionLanguage,

	Schema: "Land.Knowledge.ContributionLanguage/dev",

	Table: Tabular::Storage::Table::Upstream::ContributionLanguage::Const,

	Title: "ContributionLanguages",

	Projection: "contributionLanguages",

	Key_Mode: Summary,

	Field {
		/// The owning extension identifier (e.g. `GitHub.copilot-chat`).
		ExtensionID: String,

		/// The declared language identifier (e.g. `typescript`).
		Language: String,

		/// Declared language aliases in manifest order.
		#[serde(default)]
		Aliases: Vec<String>,

		/// Declared file extensions with their leading dot.
		#[serde(default)]
		Extensions: Vec<String>,

		/// Declared exact filenames.
		#[serde(default)]
		Filenames: Vec<String>,

		/// Declared filename glob patterns.
		#[serde(default)]
		FilenamePatterns: Vec<String>,

		/// Declared MIME types in manifest order.
		#[serde(default)]
		Mimetypes: Vec<String>,
	},

	Key: |Each: &Type| format!("{}/{}", Each.ExtensionID, Each.Language),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ExtensionID.is_empty() || Each.Language.is_empty() {
			return Err(String::from(
				"a contribution language row needs an extension id and a language id",
			));
		}

		Ok(())
	},

	Message: "every contribution language row names its extension, language, extensions and mimetypes",
}

use std::path::Path;

use Tabular::Storage::Table;
