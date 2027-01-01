//! # LibraryStore::Runtime::Junction::Junction::Sentence: one junction method

impl JunctionJunction {

	/// The label and the reason, when there is one: the text a waiting
	/// consumer prints.
	pub fn Sentence(&self) -> String {
		match &self.Why {
			Some(Why) => format!("{} ({Why})", self.Label()),

			None => self.Label(),
		}
	}
}

use super::*;
