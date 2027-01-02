//! # LibraryStore::Inventory::S2::Address::Query::Shapes_In: the shapes whose path cell lies inside `Cell`

/// The shapes whose path cell lies inside `Cell`.
pub fn Fn<'a>(
	Shapes: &'a [S2::Family::Shape::Type],

	Cell: u64,
) -> Vec<&'a S2::Family::Shape::Type> {
	Spatial::Query::Filter::In::Fn(Shapes, Cell)
}

use crate::Inventory::S2;
