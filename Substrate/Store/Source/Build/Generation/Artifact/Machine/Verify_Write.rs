//! # LibraryStore::Build::Generation::Artifact::Machine::Verify_Write

impl<K:Kind_Trait> Struct<K> {
	/// Verify after a commit and enter `Verified`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or verifier refusal.
	pub fn Verify_Write(&mut self) -> Result<(), String> {
		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		self.Kind.Verify(Plan, &self.Rendered)?;

		let Next = self.Advance("Verify")?;

		self.State = Next;

		Ok(())
	}
}

use super::*;

use super::super::Kind::Trait as Kind_Trait;
use crate::Build::Generation::Effect;
