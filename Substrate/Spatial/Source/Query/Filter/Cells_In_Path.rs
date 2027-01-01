//! # Spatial::Query::Filter::Cells_In_Path: read rows in a path's cell range
//!
//! ## Contract
//!
//! - `Fn(Read, Parts) -> Result<Vec<T>, String>` MUST read rows inside the cell
//!   of `Parts` through the caller's range reader.
//!
//! ## Limits
//!
//! - Refuses a path deeper than the 30 levels.

/// Read rows inside the cell of `Parts` through the caller's range reader.
pub fn Fn<T>(
	Read: impl FnOnce(&str, &str) -> Result<Vec<T>, String>,

	Parts: &[&str],
) -> Result<Vec<T>, String> {
	super::Cells_In::Fn(Read, crate::Cell::Embed::Cell_Of_Path::Fn(Parts)?)
}
