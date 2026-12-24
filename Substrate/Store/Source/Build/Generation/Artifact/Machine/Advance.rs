//! # LibraryStore::Build::Generation::Artifact::Machine::Advance

impl<K:Kind_Trait> Struct<K> {
	/// Advance from the current state by one event.
	pub(super) fn Advance(&self, Event:&str) -> Result<String, String> {
		self.Advance_From(&self.State, Event)
	}
}

use super::*;

use super::super::Kind::Trait as Kind_Trait;
use crate::Build::Generation::Effect;
