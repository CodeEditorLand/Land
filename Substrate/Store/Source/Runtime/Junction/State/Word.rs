//! # LibraryStore::Runtime::Junction::State::Word: the state as the word a refusal prints

use super::*;

impl Enum {
	/// The state as the word a refusal prints.
	pub fn Word(&self) -> &'static str {
		match self {
			Enum::Closed => "closed",

			Enum::Waiting => "waiting",

			Enum::Stale => "stale",
		}
	}
}
