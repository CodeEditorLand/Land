//! # Identity::BuildInfo::Render::JSON: render the build info as one JSON object
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: pretty JSON with a trailing newline, field
//!   names from `Model::Struct` serde renames.
//! - Deterministic: the same record yields identical text; no timestamps.

/// Render the build info as pretty JSON with a trailing newline.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	let mut Text = serde_json::to_string_pretty(Info)
		.unwrap_or_else(|_| String::from("{\"schema\":\"land.build-info/1\"}"));

	Text.push('\n');

	Text
}

use super::super::Model::BuildInfoModelRow;
