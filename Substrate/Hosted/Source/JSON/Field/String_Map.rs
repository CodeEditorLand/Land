//! # Hosted::JSON::Field::String_Map: an object of string fields
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Key>) -> BBTreeMap<String, String>`: the object of string
//!   fields under `Key`, empty when missing or mistyped.
//!
//! ## Limits
//!
//! - Non-string values are skipped.

/// The object of string fields under `Key`, empty when missing or mistyped.
pub fn Fn(Value:&Value, Key:&str) -> BBTreeMap<String, String> {

	Value
		.get(Key)
		.and_then(|Item| Item.as_object())
		.map(|Map| {
			Map.iter()
				.filter_map(|(Name, Value)| {
					Value.as_str().map(|Text| (Name.clone(), Text.to_string()))
				})
				.collect()
		})
		.unwrap_or_default()
}

use bbtree::unsync::BBTreeMap;

use serde_json::Value;
