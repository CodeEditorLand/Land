//! # Spatial::Query::Row::Keyed_Row: a row with a key and a value
//!
//! ## Contract
//!
//! - `RowKeyed_Row` MUST expose `Key` and `Value`.
//!
//! ## Limits
//!
//! - Two accessors only.

/// One row with a key and a string value.
pub trait RowKeyed_Row {

	fn Key(&self) -> &str;

	fn Value(&self) -> &str;
}
