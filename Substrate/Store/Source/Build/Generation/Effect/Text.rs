//! # LibraryStore::Build::Generation::Effect::Text

impl Enum {

	pub fn Text(&self) -> &'static str {
		match self {
			Enum::Write { .. } => "Write",

			Enum::Delete { .. } => "Delete",

			Enum::Record { .. } => "Record",

			Enum::Watch { .. } => "Watch",
		}
	}
}

use super::*;
