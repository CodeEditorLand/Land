//! # LibraryStore::Build::Generation::Artifact::Machine::Render: render the text and enter `Rendered`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Render the text and enter `Rendered`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or renderer refusal.
	pub fn Render(&mut self) -> Result<(), String> {
		let Next = self.Advance("Render")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Model = self
			.Model
			.as_ref()
			.ok_or_else(|| String::from("generation has no model"))?;

		let Rendered = self.Kind.Render(Plan, Model, &self.Current)?;

		self.Rendered = Rendered;

		self.State = Next;

		Ok(())
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
