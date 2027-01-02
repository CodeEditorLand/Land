//! # LibraryStore::Inventory::S2::Address::Query::Invocations_In: the invocations whose sequence's path cell lies inside `Cell`

/// The invocations whose sequence's path cell lies inside `Cell`.
pub fn Fn<'a>(
	Invocations: &'a [S2::Family::Invocation::Type],

	Sequences: &[S2::Family::Sequence::Type],

	Cell: u64,
) -> Vec<&'a S2::Family::Invocation::Type> {
	Spatial::Query::Filter::Linked_In::Fn(Invocations, Sequences, Cell)
}

use crate::Inventory::S2;
