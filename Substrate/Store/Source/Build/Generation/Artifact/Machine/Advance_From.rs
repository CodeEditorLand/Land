//! # LibraryStore::Build::Generation::Artifact::Machine::Advance_From: advance from an explicit state by one event

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Advance from an explicit state by one event.
	pub(super) fn Advance_From(
		&self,

		From: &str,

		Event: &str,
	) -> Result<String, String> {
		crate::Lifecycle::Machine::Advance::Fn(
			&self.Rows,
			"Generation",
			From,
			Event,
		)
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
