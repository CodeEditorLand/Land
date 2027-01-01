//! # LibraryStore::Runtime::Junction::Board: every junction for one consumer's needs

/// The board: every junction for one consumer's needs, and how many artefacts
/// the store holds in total.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JunctionBoard {
	pub Junctions: Vec<Junction::JunctionJunction>,

	pub Published: usize,
}

use super::*;
