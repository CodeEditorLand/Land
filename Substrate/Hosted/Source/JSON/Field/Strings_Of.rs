//! # Hosted::JSON::Field::Strings_Of: the strings of an array value
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> Vec<String>`: the strings of an array value, empty when
//!   not an array.
//!
//! ## Limits
//!
//! - Non-string items are skipped.

/// The strings of an array value, empty when not an array.
pub fn Fn(Value:&Value) -> Vec<String> {

	Value
		.as_array()
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| Text.to_string()))
				.collect()
		})
		.unwrap_or_default()
}

use serde_json::Value;
