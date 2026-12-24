//! # LibraryStore::Workflow::Claim::Type::Key

use super::*;

impl Type {
	/// The store key: one claim per consumer, producer and kind.
	pub fn Key(&self) -> String {
		format!("{}/{}/{}", self.Element, self.From, self.Kind)
	}
}
