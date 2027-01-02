//! # LibraryStore::Foundation::Replay::State: the state digest and the inputs it was reduced from

/// The state digest and the inputs it was reduced from.
pub struct ReplayStateRow {
	pub Digest: String,

	pub Inputs: Vec<(String, String)>,
}

use super::*;
