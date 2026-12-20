//! # Spatial::Query: subtree queries over path-bearing rows
//!
//! ## Contract
//!
//! - `In` MUST keep rows whose path cell parses and lies inside `Cell`;
//!   `In_Path` MUST derive `Cell` from path parts; `Linked_In` MUST keep rows
//!   whose target row's path cell lies inside `Cell`; `Lookup` MUST return the
//!   first matching key's value; `Cells_In`/`Cells_In_Path` MUST derive the
//!   range from `Cell` and call the caller's reader.
//! - A row whose path cell does not parse MUST be excluded; no rows MUST yield
//!   an empty result.
//!
//! ## Limits
//!
//! - Generic over `Path_Row`/`Link_Row`/`Keyed_Row`; concrete S2 row families
//!   live in `Store`.
//! - Store reads (`Cells_In` closure) stay with the caller; linked queries use
//!   the provided target slice.

use crate::Cell::{Cell_Of_Path, Contains, Parse_Key, Path_Cells, Range};

/// One row carrying a `>`-joined S2 path and an id.
pub trait Path_Row {

	fn Id(&self) -> &str;

	fn Path(&self) -> &str;
}

/// One row linking to a target row by id.
pub trait Link_Row {

	fn Target(&self) -> &str;
}

/// One row with a key and a string value.
pub trait Keyed_Row {

	fn Key(&self) -> &str;

	fn Value(&self) -> &str;
}

/// The deepest cell of a `>`-joined path when every segment parses.
fn Path_Cell(Path:&str) -> Option<u64> {

	let mut Last = None;

	for Segment in Path_Cells(Path) {
		Last = Some(Parse_Key(&Segment).ok()?);
	}

	Last
}

/// Rows whose path cell lies inside `Cell`.
pub fn In<'a, T:Path_Row>(Rows:&'a [T], Cell:u64) -> Vec<&'a T> {

	Rows.iter()
		.filter(|Each| {
			Path_Cell(Each.Path()).is_some_and(|Id| Contains(Cell, Id))
		})
		.collect()
}

/// Rows inside the cell of `Parts` (`Cell::Cell_Of_Path`).
pub fn In_Path<'a, T:Path_Row>(
	Rows:&'a [T],

	Parts:&[&str],
) -> Result<Vec<&'a T>, String> {

	let Cell = Cell_Of_Path(Parts)?;

	Ok(In(Rows, Cell))
}

/// Rows linked to a target whose path cell lies inside `Cell`.
pub fn Linked_In<'a, T:Link_Row, S:Path_Row>(
	Rows:&'a [T],

	Targets:&[S],

	Cell:u64,
) -> Vec<&'a T> {

	Rows.iter()
		.filter(|Each| {
			Targets
				.iter()
				.find(|One| One.Id() == Each.Target())
				.and_then(|One| Path_Cell(One.Path()))
				.is_some_and(|Id| Contains(Cell, Id))
		})
		.collect()
}

/// The value of the first row whose key matches, or `None`.
pub fn Lookup<'a, T:Keyed_Row>(Rows:&'a [T], Key:&str) -> Option<&'a str> {

	Rows.iter().find(|Each| Each.Key() == Key).map(|Each| Each.Value())
}

/// Read rows whose key lies inside `Cell` through the caller's range reader.
pub fn Cells_In<T>(
	Read:impl FnOnce(&str, &str) -> Result<Vec<T>, String>,

	Cell:u64,
) -> Result<Vec<T>, String> {

	let (Min, Max) = Range(Cell);

	Read(&Min, &Max)
}

/// Read rows inside the cell of `Parts` through the caller's range reader.
pub fn Cells_In_Path<T>(
	Read:impl FnOnce(&str, &str) -> Result<Vec<T>, String>,

	Parts:&[&str],
) -> Result<Vec<T>, String> {

	let Cell = Cell_Of_Path(Parts)?;

	Cells_In(Read, Cell)
}
