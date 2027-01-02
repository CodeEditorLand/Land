//! # Hosted::ExtensionCompatibility::TargetPlatform::Preferred_Platform: normalise a requested target platform with host fallback

/// Normalise a requested target platform; empty, `undefined`, `unknown` or
/// unsafe values fall back to the host platform.
pub fn Fn(Wanted: &str) -> String {
	let Requested = Wanted.trim().to_lowercase();

	match Requested.as_str() {
		"" | "undefined" => Current_Target_Platform(),

		Other if Is_Safe_Registry_Segment(Other) => Other.to_string(),

		_ => Current_Target_Platform(),
	}
}

use super::Current_Target_Platform::Fn as Current_Target_Platform;
use super::Is_Safe_Registry_Segment::Fn as Is_Safe_Registry_Segment;
