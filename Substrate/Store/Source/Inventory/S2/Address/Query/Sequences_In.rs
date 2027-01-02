//! # LibraryStore::Inventory::S2::Address::Query::Sequences_In: the sequences whose path cell lies inside `Cell`

/// The sequences whose path cell lies inside `Cell`.
pub fn Fn<'a>(
	Sequences: &'a [S2::Family::Sequence::Type],

	Cell: u64,
) -> Vec<&'a S2::Family::Sequence::Type> {
	Spatial::Query::Filter::In::Fn(Sequences, Cell)
}

use crate::Inventory::S2;
