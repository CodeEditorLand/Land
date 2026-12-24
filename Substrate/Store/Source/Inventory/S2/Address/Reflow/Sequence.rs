//! # LibraryStore::Inventory::S2::Address::Reflow::Sequence

use super::*;

/// Recompute a sequence's cover from its path and reseal it.
pub fn Fn(Each:&S2::Family::Sequence::Type) -> S2::Family::Sequence::Type {
	Spatial::Reflow::Apply::Fn(Each)
}
