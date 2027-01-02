//! # LibraryStore::Inventory::S2::Address::Reflow::Stale_Flows: the ids of the flows whose cover disagrees with their path

/// The ids of the flows whose cover disagrees with their path.
pub fn Fn(Row: &[S2::Family::Flow::Type]) -> Vec<String> {
	Spatial::Reflow::Stale::Fn(Row)
}

use super::*;
