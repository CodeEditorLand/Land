//! # Hosted::Map::Match: a row's `match` kind
//!
//! ## Contract
//!
//! - `Fn(<Row>) -> &str`: the row's `match` field, defaulting to `none` when
//!   missing or not a string.
//! - `MUST` default to `none` (mechanism: `unwrap_or`).
//!
//! ## Limits
//!
//! - Returns the raw string; it does not validate the kind against a set.

use serde_json::Value;

/// The row's `match` kind, defaulting to `none`.
pub fn Fn(Row:&Value) -> &str {

	Row.get("match").and_then(|Item| Item.as_str()).unwrap_or("none")
}
