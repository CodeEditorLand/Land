//! # LibraryStore::Foundation::Replay::State

use super::*;

/// The state digest and the inputs it was reduced from.
pub struct Struct {
	pub Digest:String,

	pub Inputs:Vec<(String, String)>,
}
