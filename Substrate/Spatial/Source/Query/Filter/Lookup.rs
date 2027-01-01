//! # Spatial::Query::Filter::Lookup: the first matching key's value
//!
//! ## Contract
//!
//! - `Fn(Rows, Key) -> Option<&str>` MUST return the value of the first row
//!   whose key matches, or `None`.
//!
//! ## Limits
//!
//! - First match only.

/// The value of the first row whose key matches, or `None`.
pub fn Fn<'a, T: super::super::Row::Keyed_Row::RowKeyed_Row>(
	Rows: &'a [T],

	Key: &str,
) -> Option<&'a str> {
	Rows.iter().find(|Each| Each.Key() == Key).map(|Each| Each.Value())
}
