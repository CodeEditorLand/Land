//! # LibraryStore::Workflow::Claim::Type::Key

impl Type {

	/// The store key: one claim per consumer, producer and kind.
	pub fn Key(&self) -> String {
		format!("{}/{}/{}", self.Element, self.From, self.Kind)
	}
}

use super::*;
