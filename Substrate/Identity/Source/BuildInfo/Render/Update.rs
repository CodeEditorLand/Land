//! # Identity::BuildInfo::Render::Update: render the update feed projection
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: one JSON object `{ currentVersion, channel,
//!   commit }` describing the running build an update comparison uses.
//! - Deterministic: the same record yields identical text.

/// Render the update feed projection.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	serde_json::json!({
		"channel": Info.Channel,
		"commit": Info.Commit,
		"currentVersion": Info.Version,
	})
	.to_string()
}

use super::super::Model::BuildInfoModelRow;
