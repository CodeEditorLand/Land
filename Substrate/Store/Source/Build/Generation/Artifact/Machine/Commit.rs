//! # LibraryStore::Build::Generation::Artifact::Machine::Commit: return the commit effect intent and enter `Written` or `Unchanged`

impl<K: Kind_Trait> ArtifactMachine<K> {
	/// Return the commit effect intent and enter `Written` or `Unchanged`.
	///
	/// # Errors
	///
	/// Returns a lifecycle refusal or an invalid effect refusal.
	pub fn Commit(
		&mut self,

		DryRun: bool,
	) -> Result<Effect::GenerationEffect, String> {
		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Write = self.Changed && !DryRun;

		let Next = self.Advance(match Write {
			true => "Write",

			false => "Skip",
		})?;

		let Intent = match Write {
			true => {
				Effect::GenerationEffect::Write {
					Path: self.Kind.Target(Plan),

					Bytes: self.Rendered.clone().into_bytes(),

					Producer: self.Kind.Producer().to_string(),
				}
			},

			false => {
				Effect::GenerationEffect::Record {
					Receipt: format!(
						"{}:{}",
						self.Kind.Target(Plan),
						match self.Changed {
							true => "dry-run",

							false => "unchanged",
						}
					),

					Produced_By: self.Kind.Producer().to_string(),
				}
			},
		};

		Intent.Validate()?;

		self.State = Next;

		Ok(Intent)
	}
}

use super::{super::Kind::ArtifactKindTrait as Kind_Trait, *};
use crate::Build::Generation::Effect;
