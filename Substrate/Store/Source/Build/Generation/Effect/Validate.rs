//! # LibraryStore::Build::Generation::Effect::Validate

impl Enum {

	pub fn Validate(&self) -> Result<(), String> {
		match self {
			Enum::Write { Path, Producer, .. } => {
				if Path.is_empty() {
					return Err(String::from("Write has no path"));
				}

				if Producer.is_empty() {
					return Err(String::from("Write has no producer"));
				}
			},

			Enum::Delete { Path } => {
				if Path.is_empty() {
					return Err(String::from("Delete has no path"));
				}
			},

			Enum::Watch { Path } => {
				if Path.is_empty() {
					return Err(String::from("Watch has no path"));
				}
			},

			Enum::Record { Receipt, Produced_By } => {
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
