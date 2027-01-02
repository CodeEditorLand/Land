//! # Hosted::ExtensionManifest::Row::ViewRow: one view row from `contributes.views`

/// One view row from `contributes.views`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Container: String,

	pub ID: String,

	pub Name: String,

	pub When: String,
}

use serde::{Deserialize, Serialize};
