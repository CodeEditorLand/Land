//! # Hosted::ExtensionManifest::Raw::Text: the non-empty string field reader

/// The non-empty string field `Key` of `Value`, else `None`.
pub fn Fn(Value: &Value, Key: &str) -> Option<String> {
	Value
		.get(Key)
		.and_then(|Each| Each.as_str())
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
}

use serde_json::Value;
