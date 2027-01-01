//! # Hosted::JSON::Field::Str: one string field of a JSON value
//!
//! ## Contract
//!
//! - `Fn(<Value>, <Key>) -> Option<&str>`: the string value of `Key`, or `None`
//!   when absent or not a string.
//!
//! ## Limits
//!
//! - Returns `None` for non-string fields (numbers, booleans, objects).

/// The string field `Key` of `Value`, if present and a string.
pub fn Fn<'a>(Value: &'a Value, Key: &str) -> Option<&'a str> {
	Value.get(Key).and_then(|Item| Item.as_str())
}

use serde_json::Value;
