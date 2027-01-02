//! # LibraryStore::Build::Generation::Artifact::Machine::Advance: advance from the current state by one event

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Advance from the current state by one event.
	pub(super) fn Advance(&self, Event: &str) -> Result<String, String> {
		self.Advance_From(&self.State, Event)
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
