//! # LibraryStore::Build::Generation::Artifact::Machine::Commit

impl<K:Kind_Trait> Struct<K> {
	/// Return the commit effect intent and enter `Written` or `Unchanged`.
	///
	/// # Errors
	///
	/// Returns a lifecycle refusal or an invalid effect refusal.
	pub fn Commit(&mut self, DryRun:bool) -> Result<Effect::Enum, String> {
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
				Effect::Enum::Write {
					Path:self.Kind.Target(Plan),

					Bytes:self.Rendered.clone().into_bytes(),

					Producer:self.Kind.Producer().to_string(),
				}
			},

			false => {
				Effect::Enum::Record {
					Receipt:format!(
						"{}:{}",
						self.Kind.Target(Plan),
						match self.Changed {
							true => "dry-run",

							false => "unchanged",
						}
					),

					Produced_By:self.Kind.Producer().to_string(),
				}
			},
		};

		Intent.Validate()?;

		self.State = Next;

		Ok(Intent)
	}
}

use super::*;

use super::super::Kind::Trait as Kind_Trait;
use crate::Build::Generation::Effect;
