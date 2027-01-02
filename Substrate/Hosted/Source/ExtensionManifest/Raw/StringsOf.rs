//! # Hosted::ExtensionManifest::Raw::StringsOf: the string-array reader for an already-decoded value

/// Read a string array out of an already-decoded normalized value.
pub fn Fn(Value: Option<&Value>) -> Vec<String> {
	Value
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default()
}

use serde_json::Value;
