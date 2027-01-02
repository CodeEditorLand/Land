//! # LibraryStore::Build::Generation::Artifact::Machine::Verify: validate the rendered text, compare it with the current text and enter `Compared`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Validate the rendered text, compare it with the current text and enter
	/// `Compared`.
	///
	/// # Errors
	///
	/// Returns a lifecycle, verifier or comparison refusal.
	pub fn Verify(&mut self) -> Result<(), String> {
		let Next = self.Advance("Validate")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		self.Kind.Verify(Plan, &self.Rendered)?;

		let Compare = self.Advance_From(&Next, "Compare")?;

		self.Changed = self.Rendered != self.Current;

		self.State = Compare;

		Ok(())
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
