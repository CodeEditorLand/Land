//! # Spatial::Query::Filter::In_Path: rows inside a path's cell
//!
//! ## Contract
//!
//! - `Fn(Rows, Parts) -> Result<Vec<&T>, String>` MUST return rows inside the
//!   cell of `Parts` (`Cell::Cell_Of_Path`).
//!
//! ## Limits
//!
//! - Refuses a path deeper than the 30 levels.

/// Rows inside the cell of `Parts` (`Cell::Cell_Of_Path`).
pub fn Fn<'a, T: super::super::Row::Path_Row::RowPath_Row>(
	Rows: &'a [T],

	Parts: &[&str],
) -> Result<Vec<&'a T>, String> {
	Ok(super::In::Fn(Rows, crate::Cell::Embed::Cell_Of_Path::Fn(Parts)?))
}
