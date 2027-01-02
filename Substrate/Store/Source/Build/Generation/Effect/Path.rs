//! # LibraryStore::Build::Generation::Effect::Path: path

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
