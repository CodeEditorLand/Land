//! # LibraryStore::Lifecycle::Position::Row: build one position row with the gap as discovered minus implemented, saturating at zero

pub(super) fn Fn(
	Family: &str,

	Discovered: usize,

	Modelled: usize,

	Generated: usize,

	Implemented: usize,
) -> Type {
	let Discovered = Discovered as u64;

	let Implemented = Implemented as u64;

	Type {
		Discovered,

		Family: String::from(Family),

		Gap: Discovered.saturating_sub(Implemented),

		Generated: Generated as u64,

		Implemented,

		Modelled: Modelled as u64,
	}
}

use super::*;
