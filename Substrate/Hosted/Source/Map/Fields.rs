//! # Hosted::Map::Fields: the row's candidate, surface and tile fields
//!
//! ## Contract
//!
//! - `Fn(<Row>) -> impl Iterator<Item = &str>`: yields the string `candidate`,
//!   `surface` and `tile` fields (through `Field::Fn`).
//! - `MUST` emit the fields in the order `candidate`, `surface`, `tile`
//!   (mechanism: the key array order).
//!
//! ## Limits
//!
//! - Skips missing or non-string fields.
//! - Does not read `provider`, `state` or any other field.

use serde_json::Value;

/// The string `candidate`, `surface` and `tile` fields of a row.
pub fn Fn<'a>(Row:&'a Value) -> impl Iterator<Item = &'a str> + 'a {

	["candidate", "surface", "tile"]
		.into_iter()
		.filter_map(move |Key| super::Field::Fn(Row, Key))
}
