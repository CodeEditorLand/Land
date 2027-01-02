//! # LibraryStore::Build::Generation::Artifact::Machine::Verify_Write: verify after a commit and enter `Verified`

impl<K: Kind_Trait> ArtifactMachine<K> {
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

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
