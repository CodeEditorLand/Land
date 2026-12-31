//! # Identity::BuildInfo::Render::Telemetry: render the OTLP resource attributes
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: one JSON array of OTLP resource attribute
//!   entries (`service.version`, `land.build.channel`, `land.build.kind`,
//!   `land.build.platform`) in `{ key, value: { stringValue } }` shape.
//! - Deterministic: the same record yields identical text.

/// Render the OTLP resource attribute projection.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	let Rows:Vec<serde_json::Value> = vec![
		("service.version", &Info.Version),
		("land.build.channel", &Info.Channel),
		("land.build.kind", &Info.Build_Kind),
		("land.build.platform", &Info.Platform),
	]
	.into_iter()
	.map(|(Key, Value)| {
		serde_json::json!({
			"key": Key,
			"value": { "stringValue": Value },
		})
	})
	.collect();

	serde_json::to_string(&Rows).unwrap_or_else(|_| String::from("[]"))
}

use super::super::Model::BuildInfoModelRow;
