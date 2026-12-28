//! # LibraryStore::Build::Generation::States

/// The sorted, deduplicated lifecycle states of the `Generation` machine.
pub fn Fn() -> Vec<String> {

	crate::Lifecycle::Machine::States::Fn(
		&crate::Lifecycle::Machine::Defaults(),

		"Generation",
	)
}

use super::*;
