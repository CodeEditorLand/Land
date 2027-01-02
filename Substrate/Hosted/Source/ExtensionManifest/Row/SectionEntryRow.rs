//! # Hosted::ExtensionManifest::Row::SectionEntryRow: one typed contributes section entry

/// One typed `contributes` section entry: the classified section key, the group
/// key for object-grouped sections (`menus`, `views`, `viewsContainers`,
/// `terminal`, `configuration`, `configurationDefaults`), the array index or
/// group ordinal, the extracted entry identifier and the complete declared
/// value verbatim. Arrays contribute one row per element, object-grouped
/// sections one row per group key, and scalar sections one row, so the number
/// of rows of a section equals its `SectionRow::Count`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Struct {
	pub Section: String,

	pub Group: String,

	pub Index: u32,

	pub ID: String,

	pub Value: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
