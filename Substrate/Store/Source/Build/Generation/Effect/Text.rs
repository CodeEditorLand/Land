//! # LibraryStore::Build::Generation::Effect::Text: the effect kind's name: Write, Delete, Record or Watch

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
