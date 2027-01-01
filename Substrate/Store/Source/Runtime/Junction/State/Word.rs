//! # LibraryStore::Runtime::Junction::State::Word: the state as the word a refusal prints

impl JunctionStateEnum {

	/// The state as the word a refusal prints.
	pub fn Word(&self) -> &'static str {
		match self {
			JunctionStateEnum::Closed => "closed",

			JunctionStateEnum::Waiting => "waiting",

			JunctionStateEnum::Stale => "stale",
		}
	}
}

use super::*;
