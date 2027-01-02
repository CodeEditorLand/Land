//! # Hosted::ExtensionManifest::Raw::OptionalValue: the non-null field value reader

/// Optional non-null value copied from the raw manifest.
pub fn Fn(Value: &Value, Key: &str) -> Option<Value> {
	Value.get(Key).filter(|Each| !Each.is_null()).cloned()
}

use serde_json::Value;
