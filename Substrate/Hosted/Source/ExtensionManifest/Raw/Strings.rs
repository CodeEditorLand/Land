//! # Hosted::ExtensionManifest::Raw::Strings: the sorted, deduplicated string-array field reader

/// The sorted, deduplicated string array at `Key`, or an empty list.
pub fn Fn(Value: &Value, Key: &str) -> Vec<String> {
	let mut Out: Vec<String> = Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default();

	Out.sort();

	Out.dedup();

	Out
}

use serde_json::Value;
