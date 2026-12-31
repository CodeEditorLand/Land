//! # Identity::BuildInfo::Render::Tauri: render the Tauri configuration projection
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: one JSON object carrying the `version` field
//!   Tauri reads for the packaged application version; the tracked
//!   `tauri.conf.json` is spliced to the same value and the build-time
//!   `--config` override merges this projection.
//! - Deterministic: the same record yields identical text.

/// Render the Tauri configuration projection.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	format!(
		"{{\n\t\"version\": {}\n}}\n",
		serde_json::to_string(&Info.Version)
			.unwrap_or_else(|_| String::from("\"\""))
	)
}

use super::super::Model::BuildInfoModelRow;
