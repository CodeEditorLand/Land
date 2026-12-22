//! # LibraryStore::S2::Query: subtree queries over the S2 rows
//!
//! ## Contract
//!
//! - `Shapes_In`, `Sequences_In`, `Flows_In` and `Invocations_In` MUST filter
//!   S2 rows to cells inside the query cell (`S2::Cell::Contains`); `*_In_Text`
//!   MUST derive the query cell from a path.
//! - A row whose cell key does not parse MUST be excluded; a query cell with no
//!   rows MUST return an empty result, not an error.
//!
//! ## Limits
//!
//! - A cell prefix is a subtree; the same filter is the semantics a redb range
//!   scan will use.
//! - Query only; validation reports malformed cells.

use crate::S2;

impl Spatial::Query::Path_Row for S2::Shape::Type {

	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
}

impl Spatial::Query::Path_Row for S2::Sequence::Type {

	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
}

impl Spatial::Query::Path_Row for S2::Flow::Type {

	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
}

impl Spatial::Query::Link_Row for S2::Invocation::Type {

	fn Target(&self) -> &str { &self.Sequence }
}

/// The shapes whose path cell lies inside `Cell`.
pub fn Shapes_In<'a>(
	Shapes:&'a [S2::Shape::Type],

	Cell:u64,
) -> Vec<&'a S2::Shape::Type> {

	Spatial::Query::In(Shapes, Cell)
}

/// The shapes inside the cell of `Parts` (`S2::Cell::Cell_Of_Path`).
pub fn Shapes_In_Path<'a>(
	Shapes:&'a [S2::Shape::Type],

	Parts:&[&str],
) -> Result<Vec<&'a S2::Shape::Type>, String> {

	Spatial::Query::In_Path(Shapes, Parts)
}

/// The sequences whose path cell lies inside `Cell`.
pub fn Sequences_In<'a>(
	Sequences:&'a [S2::Sequence::Type],

	Cell:u64,
) -> Vec<&'a S2::Sequence::Type> {

	Spatial::Query::In(Sequences, Cell)
}

/// The flows whose path cell lies inside `Cell`.
pub fn Flows_In<'a>(
	Flows:&'a [S2::Flow::Type],

	Cell:u64,
) -> Vec<&'a S2::Flow::Type> {

	Spatial::Query::In(Flows, Cell)
}

/// The invocations whose sequence's path cell lies inside `Cell`.
pub fn Invocations_In<'a>(
	Invocations:&'a [S2::Invocation::Type],

	Sequences:&[S2::Sequence::Type],

	Cell:u64,
) -> Vec<&'a S2::Invocation::Type> {

	Spatial::Query::Linked_In(Invocations, Sequences, Cell)
}

/// The `S2Cell` rows whose cell lies inside `Cell`, read by one redb range
/// scan over the cell-keyed table (`S2::Cell::Range`).
pub fn Cells_In(
	Store:&std::path::Path,

	Cell:u64,
) -> Result<Vec<crate::S2::Cell::Type>, String> {

	Spatial::Query::Cells_In(
		|Min, Max| {
			crate::Family::Read_Range::<crate::S2::Cell::Type>(
				Store,

				Tabular::Table::S2Cell,

				Min,

				Max,
			)
		},

		Cell,
	)
}

/// The `S2Cell` rows inside the cell of `Parts`.
pub fn Cells_In_Path(
	Store:&std::path::Path,

	Parts:&[&str],
) -> Result<Vec<crate::S2::Cell::Type>, String> {

	Spatial::Query::Cells_In_Path(
		|Min, Max| {
			crate::Family::Read_Range::<crate::S2::Cell::Type>(
				Store,

				Tabular::Table::S2Cell,

				Min,

				Max,
			)
		},

		Parts,
	)
}
