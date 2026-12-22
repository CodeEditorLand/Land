//! # Hosted::Map::Rows: the `files` array of a map value
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<&[Value]>`: the `files` array when present and an
//!   array.
//! - `MUST` return `None` for a missing or mistyped `files` key (mechanism:
//!   `and_then`).
//!
//! ## Limits
//!
//! - Does not require a `files` array; callers decide whether a missing array
//!   is an error or an empty map.

use serde_json::Value;

/// The `files` array of a map value, when present and an array.
pub fn Fn(Value:&Value) -> Option<&[Value]> {

	Value
		.get("files")
		.and_then(|Item| Item.as_array())
		.map(|Rows| Rows.as_slice())
}
