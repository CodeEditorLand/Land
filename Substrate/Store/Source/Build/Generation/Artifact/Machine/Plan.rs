//! # LibraryStore::Build::Generation::Artifact::Machine::Plan: build the plan and enter `Planned`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Build the plan and enter `Planned`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or generator refusal.
	pub fn Plan(&mut self, Input: &K::Input) -> Result<(), String> {
		let Next = self.Advance("Plan")?;

		let Plan = self.Kind.Plan(Input)?;

		self.Plan = Some(Plan);

		self.State = Next;

		Ok(())
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
