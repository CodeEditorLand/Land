//! # Hosted::ExtensionCompatibility::Dependency::Declared_Dependencies_Of: the extension dependency strings declared by a raw manifest value

/// The extension dependency strings declared by a raw manifest value,
/// preserving declaration order (non-string entries are skipped).
pub fn Fn(Manifest: &Value) -> Vec<String> {
	Manifest
		.get("extensionDependencies")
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
