//! # Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_Manifest: the platform stamped into a manifest __metadata.targetPlatform

/// The platform stamped into a manifest's `__metadata.targetPlatform`, when
/// present and concrete.
pub fn Fn(Manifest: &Value) -> Option<String> {
	Manifest
		.get("__metadata")
		.and_then(|Metadata| Metadata.get("targetPlatform"))
		.and_then(Value::as_str)
		.and_then(Normalize_Target_Platform)
}

use serde_json::Value;

use super::Normalize_Target_Platform::Fn as Normalize_Target_Platform;
