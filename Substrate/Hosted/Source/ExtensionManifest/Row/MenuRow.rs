//! # Hosted::ExtensionManifest::Row::MenuRow: one menu row from `contributes.menus`

/// One menu row from `contributes.menus`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Command: String,

	pub Group: String,

	pub Menu: String,

	pub When: String,
}

use serde::{Deserialize, Serialize};
