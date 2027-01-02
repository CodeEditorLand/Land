//! # Hosted::ExtensionManifest::Row::SectionRow: one contributes section count

/// One contributes section count.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	pub Count: usize,

	pub Name: String,
}

use serde::{Deserialize, Serialize};
