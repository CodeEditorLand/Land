//! # LibraryStore::Projection::Listener::Delta: one listener's row delta for one committed transaction: the keys added and removed in the watched table

/// One listener's row delta for one committed transaction: the keys added and
/// removed in the watched table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListenerDelta {
	pub Seq: u64,

	pub Listener: String,

	pub Inserts: Vec<String>,

	pub Deletes: Vec<String>,
}

use super::*;
