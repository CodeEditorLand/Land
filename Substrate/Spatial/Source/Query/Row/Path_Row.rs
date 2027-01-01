//! # Spatial::Query::Row::Path_Row: a row with a path and an id
//!
//! ## Contract
//!
//! - `RowPath_Row` MUST expose `ID` and a `>`-joined S2 `Path`.
//!
//! ## Limits
//!
//! - Two accessors only.

/// One row carrying a `>`-joined S2 path and an id.
pub trait RowPath_Row {

	fn ID(&self) -> &str;

	fn Path(&self) -> &str;
}
