//! # Hosted::ExtensionManifest::Row::GrammarRow: one grammar row from `contributes.grammars`

/// One grammar row from `contributes.grammars`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Language: String,

	pub Path: String,

	pub ScopeName: String,
}

use serde::{Deserialize, Serialize};
