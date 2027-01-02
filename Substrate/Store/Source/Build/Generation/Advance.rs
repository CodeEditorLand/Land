//! # LibraryStore::Build::Generation::Advance: the pure lifecycle transition for one generation state and event

/// The pure lifecycle transition for one generation state and event.
///
/// # Errors
///
/// Returns the named refusal when the authored `Generation` rows have no such
/// transition.
pub fn Fn(From: &str, Event: &str) -> Result<String, String> {
	crate::Lifecycle::Machine::Advance::Fn(
		&crate::Lifecycle::Machine::Defaults(),
		"Generation",
		From,
		Event,
	)
}

use super::*;
