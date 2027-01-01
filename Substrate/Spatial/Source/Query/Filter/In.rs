//! # Spatial::Query::Filter::In: rows inside a cell
//!
//! ## Contract
//!
//! - `Fn(Rows, Cell) -> Vec<&T>` MUST keep rows whose path cell parses and lies
//!   inside `Cell`.
//!
//! ## Limits
//!
//! - A row whose path cell does not parse is excluded.

/// Rows whose path cell lies inside `Cell`.
pub fn Fn<'a, T: super::super::Row::Path_Row::RowPath_Row>(
	Rows: &'a [T],

	Cell: u64,
) -> Vec<&'a T> {
	Rows.iter()
		.filter(|Each| {
			super::Path_Cell::Fn(Each.Path())
				.is_some_and(|ID| crate::Cell::Tree::Contains::Fn(Cell, ID))
		})
		.collect()
}
