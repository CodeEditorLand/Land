//! # Hosted::Dictionary::Surfaces: lenient `surfaces` extraction
//!
//! ## Contract
//!
//! - `Fn(&Value) -> BBTreeSet<String>`: the string `surfaces` entries of a
//!   parsed dictionary; a missing or mistyped array and non-string entries are
//!   ignored.
//! - `MUST` return an empty set rather than refusing a malformed shape
//!   (mechanism: `unwrap_or_default`).
//!
//! ## Limits
//!
//! - Does not report why an entry was skipped.
//! - Empty strings are kept as strings; `Checked::Fn` drops them.

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Lenient `surfaces` extraction: missing/mistyped arrays and non-strings are
/// ignored.
pub fn Fn(Value:&Value) -> BBTreeSet<String> {

	Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| Text.to_string()))
				.collect()
		})
		.unwrap_or_default()
}
