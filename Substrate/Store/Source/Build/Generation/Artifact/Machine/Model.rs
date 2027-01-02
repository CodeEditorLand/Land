//! # LibraryStore::Build::Generation::Artifact::Machine::Model: derive the model and enter `Derived`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Derive the model and enter `Derived`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or generator refusal.
	pub fn Model(&mut self) -> Result<(), String> {
		let Next = self.Advance("Model")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Model = self.Kind.Model(Plan)?;

		self.Model = Some(Model);

		self.State = Next;

		Ok(())
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
