//! # LibraryStore::Foundation::Replay::State

/// The state digest and the inputs it was reduced from.
pub struct ReplayStateRow {
	pub Digest: String,

	pub Inputs: Vec<(String, String)>,
}

use super::*;
