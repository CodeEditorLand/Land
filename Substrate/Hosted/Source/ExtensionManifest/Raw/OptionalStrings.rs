//! # Hosted::ExtensionManifest::Raw::OptionalStrings: the presence-preserving optional string-array reader

/// Optional string array preserving declaration order and presence: absent or
/// non-array fields yield `None`, an explicit array yields `Some`.
pub fn Fn(Value: &Value, Key: &str) -> Option<Vec<String>> {
	Value.get(Key).and_then(Value::as_array).map(|Items| {
		Items
			.iter()
			.filter_map(|Each| Each.as_str().map(str::to_string))
			.collect()
	})
}

use serde_json::Value;
