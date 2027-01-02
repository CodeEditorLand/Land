//! # LibraryStore::Build::Generation::Effect::Path: the effect's path, or none for a record effect

impl GenerationEffect {
	pub fn Path(&self) -> Option<&str> {
		match self {
			GenerationEffect::Write { Path, .. } => Some(Path),

			GenerationEffect::Delete { Path } => Some(Path),

			GenerationEffect::Watch { Path } => Some(Path),

			GenerationEffect::Record { .. } => None,
		}
	}
}

use super::*;
