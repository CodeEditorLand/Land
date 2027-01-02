//! # LibraryStore::Inventory::S2::Address::Reflow::Stale_Sequences: the ids of the sequences whose cover disagrees with their path

/// The ids of the sequences whose cover disagrees with their path.
pub fn Fn(Row: &[S2::Family::Sequence::Type]) -> Vec<String> {
	Spatial::Reflow::Stale::Fn(Row)
}

use super::*;
