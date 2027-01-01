//! # LibraryStore::Flow::Fanout::Change

/// One table's row changes inside a commitlog write set: the keys added and
/// the keys removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FanoutChangeRow {
	pub Table: String,

	pub Added: Vec<String>,

	pub Removed: Vec<String>,
}

use super::*;
