//! # Graph::Structure::Cell::Check: Cell::Check

/// Check that the cell is named and its ports and attributes are unique.
pub fn Fn(Cell:&super::Struct) -> Result<(), String> {

	super::Validate_Cell(&Cell.Body)
}
