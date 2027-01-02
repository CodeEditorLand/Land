//! # Hosted::ExtensionManifest::Section::Section_Count: declared units in one contributes section value

/// Number of declared units in one contributes section value: array length,
/// object key count or 1; the same measure the `Sections` counts carry.
pub fn Fn(Value: &Value) -> usize {
	match Value {
		Value::Array(Items) => Items.len(),

		Value::Object(Entries) => Entries.len(),

		_ => 1,
	}
}

use serde_json::Value;
