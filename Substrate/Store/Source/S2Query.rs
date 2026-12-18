//! # Store::S2Query: subtree queries over the S2 rows
//!
//! ## Contract
//!
//! - `Shapes_In`, `Sequences_In`, `Flows_In` and `Invocations_In` MUST filter
//!   S2 rows to cells inside the query cell (`S2Cell::Contains`); `*_In_Text`
//!   MUST derive the query cell from a path.
//! - A row whose cell key does not parse MUST be excluded; a query cell with no
//!   rows MUST return an empty result, not an error.
//!
//! ## Limits
//!
//! - A cell prefix is a subtree; the same filter is the semantics a redb range
//!   scan will use.
//! - Query only; validation reports malformed cells.

use crate::{S2Flow, S2Invocation, S2Sequence, S2Shape};

fn Cell_Of(Key:&str) -> Option<u64> { crate::S2Cell::Parse_Key(Key).ok() }

/// The shapes whose path cell lies inside `Cell`.
pub fn Shapes_In<'a>(
	Shapes:&'a [S2Shape::Type],

	Cell:u64,
) -> Vec<&'a S2Shape::Type> {
	Shapes
		.iter()
		.filter(|Each| {
			Cell_Of(&Each.Path)
				.is_some_and(|Id| crate::S2Cell::Contains(Cell, Id))
		})
		.collect()
}

/// The shapes inside the cell of `Parts` (`S2Cell::Cell_Of_Path`).
pub fn Shapes_In_Path<'a>(
	Shapes:&'a [S2Shape::Type],

	Parts:&[&str],
) -> Result<Vec<&'a S2Shape::Type>, String> {
	let Cell = crate::S2Cell::Cell_Of_Path(Parts)?;

	Ok(Shapes_In(Shapes, Cell))
}

/// The sequences whose path cell lies inside `Cell`.
pub fn Sequences_In<'a>(
	Sequences:&'a [S2Sequence::Type],

	Cell:u64,
) -> Vec<&'a S2Sequence::Type> {
	Sequences
		.iter()
		.filter(|Each| {
			Cell_Of(&Each.Path)
				.is_some_and(|Id| crate::S2Cell::Contains(Cell, Id))
		})
		.collect()
}

/// The flows whose path cell lies inside `Cell`.
pub fn Flows_In<'a>(
	Flows:&'a [S2Flow::Type],

	Cell:u64,
) -> Vec<&'a S2Flow::Type> {
	Flows
		.iter()
		.filter(|Each| {
			Cell_Of(&Each.Path)
				.is_some_and(|Id| crate::S2Cell::Contains(Cell, Id))
		})
		.collect()
}

/// The invocations whose sequence's path cell lies inside `Cell`.
pub fn Invocations_In<'a>(
	Invocations:&'a [S2Invocation::Type],

	Sequences:&[S2Sequence::Type],

	Cell:u64,
) -> Vec<&'a S2Invocation::Type> {
	Invocations
		.iter()
		.filter(|Each| {
			Sequences
				.iter()
				.find(|One| One.Id == Each.Sequence)
				.and_then(|One| Cell_Of(&One.Path))
				.is_some_and(|Id| crate::S2Cell::Contains(Cell, Id))
		})
		.collect()
}

/// The `S2Cell` rows whose cell lies inside `Cell`, read by one redb range
/// scan over the cell-keyed table (`S2Cell::Range`).
pub fn Cells_In(
	Store:&std::path::Path,

	Cell:u64,
) -> Result<Vec<crate::S2Cell::Type>, String> {
	let (Min, Max) = crate::S2Cell::Range(Cell);

	crate::Family::Read_Range::<crate::S2Cell::Type>(
		Store,
		crate::Table::S2Cell,
		&Min,
		&Max,
	)
}

/// The `S2Cell` rows inside the cell of `Parts`.
pub fn Cells_In_Path(
	Store:&std::path::Path,

	Parts:&[&str],
) -> Result<Vec<crate::S2Cell::Type>, String> {
	let Cell = crate::S2Cell::Cell_Of_Path(Parts)?;

	Cells_In(Store, Cell)
}
