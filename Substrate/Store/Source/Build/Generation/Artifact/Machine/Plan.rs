//! # LibraryStore::Build::Generation::Artifact::Machine::Plan

impl<K:Kind_Trait> Struct<K> {
	/// Build the plan and enter `Planned`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or generator refusal.
	pub fn Plan(&mut self, Input:&K::Input) -> Result<(), String> {
		let Next = self.Advance("Plan")?;

		let Plan = self.Kind.Plan(Input)?;

		self.Plan = Some(Plan);

		self.State = Next;

		Ok(())
	}
}

use super::*;

use super::super::Kind::Trait as Kind_Trait;
use crate::Build::Generation::Effect;
