//! # Hosted::ExtensionCompatibility::Dependency::Declared_Pack_Of: the extension pack strings declared by a raw manifest value

/// The extension pack strings declared by a raw manifest value, preserving
/// declaration order.
pub fn Fn(Manifest: &Value) -> Vec<String> {
	Manifest
		.get("extensionPack")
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
