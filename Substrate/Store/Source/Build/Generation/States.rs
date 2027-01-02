//! # LibraryStore::Build::Generation::States: the sorted, deduplicated lifecycle states of the `Generation` machine

/// The sorted, deduplicated lifecycle states of the `Generation` machine.
pub fn Fn() -> Vec<String> {
	crate::Lifecycle::Machine::States::Fn(
		&crate::Lifecycle::Machine::Defaults(),
		"Generation",
	)
}

use super::*;
