//! # LibraryStore::Runtime::Junction::State: what a junction is doing

/// What a junction is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JunctionStateEnum {

	/// A matching artefact exists and its bytes hash to the recorded digest.
	Closed,

	/// No matching artefact is published.
	Waiting,

	/// A matching artefact is published, but its bytes no longer match.
	Stale,
}

pub mod Word;

use super::*;
