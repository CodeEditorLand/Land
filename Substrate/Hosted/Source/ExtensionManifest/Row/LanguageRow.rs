//! # Hosted::ExtensionManifest::Row::LanguageRow: one language row from `contributes.languages`

/// One language row from `contributes.languages`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Aliases: Vec<String>,

	pub Extensions: Vec<String>,

	pub FilenamePatterns: Vec<String>,

	pub Filenames: Vec<String>,

	pub ID: String,

	/// `contributes.languages[].mimetypes` in manifest order; an older
	/// normalized row without the field decodes empty.
	#[serde(default)]
	pub Mimetypes: Vec<String>,
}

use serde::{Deserialize, Serialize};
