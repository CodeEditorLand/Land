//! # Spatial::Query::Filter::Linked_In: rows linked into a cell
//!
//! ## Contract
//!
//! - `Fn(Rows, Targets, Cell) -> Vec<&T>` MUST keep rows linked to a target
//!   whose path cell lies inside `Cell`.
//!
//! ## Limits
//!
//! - Uses the provided target slice; no store read.

/// Rows linked to a target whose path cell lies inside `Cell`.
pub fn Fn<
	'a,
	T: super::super::Row::Link_Row::RowLink_Row,
	S: super::super::Row::Path_Row::RowPath_Row,
>(
	Rows: &'a [T],

	Targets: &[S],

	Cell: u64,
) -> Vec<&'a T> {
	Rows.iter()
		.filter(|Each| {
			Targets
				.iter()
				.find(|One| One.ID() == Each.Target())
				.and_then(|One| super::Path_Cell::Fn(One.Path()))
				.is_some_and(|ID| crate::Cell::Tree::Contains::Fn(Cell, ID))
		})
		.collect()
}
