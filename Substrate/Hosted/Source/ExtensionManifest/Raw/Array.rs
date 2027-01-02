//! # Hosted::ExtensionManifest::Raw::Array: the array field slice reader

/// The array field at `Key` as a slice, or an empty slice when absent or
/// non-array.
pub fn Fn<'a>(Value: &'a Value, Key: &str) -> &'a [Value] {
	Value
		.get(Key)
		.and_then(|Each| Each.as_array())
		.map(Vec::as_slice)
		.unwrap_or(&[])
}

use serde_json::Value;
