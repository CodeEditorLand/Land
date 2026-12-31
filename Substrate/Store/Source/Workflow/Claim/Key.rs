//! # LibraryStore::Workflow::Claim::Type::Key

impl WorkflowClaim {
	/// The store key: one claim per consumer, producer and kind.
	pub fn Key(&self) -> String {
		format!("{}/{}/{}", self.Element, self.From, self.Kind)
	}
}

use super::*;
