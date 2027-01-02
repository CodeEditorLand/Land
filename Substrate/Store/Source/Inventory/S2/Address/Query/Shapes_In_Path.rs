//! # LibraryStore::Inventory::S2::Address::Query::Shapes_In_Path: the shapes inside the cell of `Parts` (`S2::Family::Cell::Cell_Of_Path`)

/// The shapes inside the cell of `Parts` (`S2::Family::Cell::Cell_Of_Path`).
pub fn Fn<'a>(
	Shapes: &'a [S2::Family::Shape::Type],

	Parts: &[&str],
) -> Result<Vec<&'a S2::Family::Shape::Type>, String> {
	Spatial::Query::Filter::In_Path::Fn(Shapes, Parts)
}

use crate::Inventory::S2;
