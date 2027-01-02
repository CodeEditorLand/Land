//! # LibraryStore::Build::Generation::Effect::Text: text

impl GenerationEffect {
	pub fn Text(&self) -> &'static str {
		match self {
			GenerationEffect::Write { .. } => "Write",

			GenerationEffect::Delete { .. } => "Delete",

			GenerationEffect::Record { .. } => "Record",

			GenerationEffect::Watch { .. } => "Watch",
		}
	}
}

use super::*;
