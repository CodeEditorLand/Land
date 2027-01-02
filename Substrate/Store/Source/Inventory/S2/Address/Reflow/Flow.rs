//! # LibraryStore::Inventory::S2::Address::Reflow::Flow: recompute a flow's cover from its path and reseal it

/// Recompute a flow's cover from its path and reseal it.
pub fn Fn(Each: &S2::Family::Flow::Type) -> S2::Family::Flow::Type {
	Spatial::Reflow::Apply::Fn(Each)
}

use super::*;
