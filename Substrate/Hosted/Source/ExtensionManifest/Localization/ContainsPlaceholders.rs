//! # Hosted::ExtensionManifest::Localization::ContainsPlaceholders: whether any string is a %placeholder% key

/// Whether any string anywhere in `Value` is a `%placeholder%` key.
pub fn Fn(Value: &Value) -> bool {
	match Value {
		Value::String(Text) => {
			Text.len() >= 2
				&& Text.starts_with('%')
				&& Text.ends_with('%')
				&& !Text[1..Text.len() - 1].contains('%')
		},

		Value::Array(Items) => Items.iter().any(|Each| Fn(Each)),

		Value::Object(Object) => Object.values().any(|Each| Fn(Each)),

		_ => false,
	}
}

use serde_json::Value;
