//! # LibraryStore::Inventory::S2::Address::Reflow::Sequence: recompute a sequence's cover from its path and reseal it

/// Recompute a sequence's cover from its path and reseal it.
pub fn Fn(Each: &S2::Family::Sequence::Type) -> S2::Family::Sequence::Type {
	Spatial::Reflow::Apply::Fn(Each)
}

use super::*;
