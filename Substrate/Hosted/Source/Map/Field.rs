//! # Hosted::Map::Field: a string row field
//!
//! ## Contract
//!
//! - `Fn(<Row>, <Key>) -> Option<&str>`: the string value of `Key` on a row, or
//!   `None` when absent or not a string.
//! - `MUST` borrow from the row (mechanism: `as_str`).
//!
//! ## Limits
//!
//! - Returns `None` for non-string fields (numbers, booleans, objects).

/// A string row field (delegates to `Hosted::JSON::Field::Str::Fn`).
pub fn Fn<'a>(Row: &'a Value, Key: &str) -> Option<&'a str> {
	crate::JSON::Field::Str::Fn(Row, Key)
}

use serde_json::Value;
