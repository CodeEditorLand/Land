//! # LibraryStore::Inventory::S2::Address::Query::Flows_In: the flows whose path cell lies inside `Cell`

/// The flows whose path cell lies inside `Cell`.
pub fn Fn<'a>(
	Flows: &'a [S2::Family::Flow::Type],

	Cell: u64,
) -> Vec<&'a S2::Family::Flow::Type> {
	Spatial::Query::Filter::In::Fn(Flows, Cell)
}

use crate::Inventory::S2;
