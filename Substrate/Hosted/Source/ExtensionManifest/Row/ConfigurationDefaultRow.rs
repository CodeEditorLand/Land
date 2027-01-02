//! # Hosted::ExtensionManifest::Row::ConfigurationDefaultRow: one language-scoped default row from `contributes.configurationDefaults`

/// One language-scoped default row from `contributes.configurationDefaults`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Struct {
	pub Key: String,

	pub Value: Value,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
