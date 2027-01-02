//! # LibraryStore::Lifecycle::Transition::Next: the first transition matching one surface (its id or `*`), source kind and event, or `None` when the machine has no such edge

/// The first transition matching one surface (its id or `*`), source kind and
/// event, or `None` when the machine has no such edge.
pub fn Fn<'a>(
	Rows: &'a [Type],

	Surface: &str,

	From: &str,

	Event: &str,
) -> Option<&'a Type> {
	Rows.iter().find(|Each| {
		(Each.Surface == Surface || Each.Surface == "*")
			&& Each.From == From
			&& Each.Event == Event
	})
}

use super::*;
