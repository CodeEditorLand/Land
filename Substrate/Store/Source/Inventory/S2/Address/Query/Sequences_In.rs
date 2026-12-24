//! # LibraryStore::Inventory::S2::Address::Query::Sequences_In

use crate::Inventory::S2;

/// The sequences whose path cell lies inside `Cell`.
pub fn Fn<'a>(
	Sequences:&'a [S2::Family::Sequence::Type],

	Cell:u64,
) -> Vec<&'a S2::Family::Sequence::Type> {
	Spatial::Query::Filter::In::Fn(Sequences, Cell)
}
