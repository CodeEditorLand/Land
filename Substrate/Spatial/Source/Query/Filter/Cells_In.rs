//! # Spatial::Query::Filter::Cells_In: read rows in a cell range
//!
//! ## Contract
//!
//! - `Fn(Read, Cell) -> Result<Vec<T>, String>` MUST read rows whose key lies
//!   inside `Cell` through the caller's range reader.
//!
//! ## Limits
//!
//! - Store reads stay with the caller's closure.

/// Read rows whose key lies inside `Cell` through the caller's range reader.
pub fn Fn<T>(
	Read: impl FnOnce(&str, &str) -> Result<Vec<T>, String>,

	Cell: u64,
) -> Result<Vec<T>, String> {
	let (Min, Max) = crate::Cell::Tree::Range::Fn(Cell);

	Read(&Min, &Max)
}
