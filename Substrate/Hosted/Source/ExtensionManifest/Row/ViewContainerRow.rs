//! # Hosted::ExtensionManifest::Row::ViewContainerRow: one view container row from `contributes.viewsContainers`

/// One view container row from `contributes.viewsContainers`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub ID: String,

	pub Location: String,

	pub Title: String,
}

use serde::{Deserialize, Serialize};
