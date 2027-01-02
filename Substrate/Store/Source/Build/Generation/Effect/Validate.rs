//! # LibraryStore::Build::Generation::Effect::Validate: validate an effect's required fields and name the empty or missing one

impl GenerationEffect {
	pub fn Validate(&self) -> Result<(), String> {
		match self {
			GenerationEffect::Write { Path, Producer, .. } => {
				if Path.is_empty() {
					return Err(String::from("Write has no path"));
				}

				if Producer.is_empty() {
					return Err(String::from("Write has no producer"));
				}
			},

			GenerationEffect::Delete { Path } => {
				if Path.is_empty() {
					return Err(String::from("Delete has no path"));
				}
			},

			GenerationEffect::Watch { Path } => {
				if Path.is_empty() {
					return Err(String::from("Watch has no path"));
				}
			},

			GenerationEffect::Record { Receipt, Produced_By } => {
				if Receipt.is_empty() || Produced_By.is_empty() {
					return Err(String::from(
						"Record needs a receipt and a producer",
					));
				}
			},
		}

		Ok(())
	}
}

use super::*;
