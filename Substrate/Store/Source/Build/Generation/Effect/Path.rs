//! # LibraryStore::Build::Generation::Effect::Path

impl Enum {

	pub fn Path(&self) -> Option<&str> {
		match self {
			Enum::Write { Path, .. } => Some(Path),

			Enum::Delete { Path } => Some(Path),

			Enum::Watch { Path } => Some(Path),

			Enum::Record { .. } => None,
		}
	}
}

use super::*;
