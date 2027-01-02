//! # Hosted::ExtensionManifest::Row::ThemeRow: one theme row from `contributes.themes`, `iconThemes` or `productIconThemes`

/// One theme row from `contributes.themes` / `iconThemes` /
/// `productIconThemes`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub ID: String,

	pub Kind: String,

	pub Label: String,

	pub Path: String,

	pub UITheme: String,
}

use serde::{Deserialize, Serialize};
