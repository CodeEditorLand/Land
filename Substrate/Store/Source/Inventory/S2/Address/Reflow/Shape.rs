//! # LibraryStore::Inventory::S2::Address::Reflow::Shape: recompute a shape's cover from its path and reseal it

/// Recompute a shape's cover from its path and reseal it.
pub fn Fn(Each: &S2::Family::Shape::Type) -> S2::Family::Shape::Type {
	Spatial::Reflow::Apply::Fn(Each)
}

use super::*;
