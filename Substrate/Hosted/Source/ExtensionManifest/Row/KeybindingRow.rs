//! # Hosted::ExtensionManifest::Row::KeybindingRow: one keybinding row from `contributes.keybindings`

/// One keybinding row from `contributes.keybindings`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Command: String,

	pub Key: String,

	pub Platform: String,

	pub When: String,
}

use serde::{Deserialize, Serialize};
