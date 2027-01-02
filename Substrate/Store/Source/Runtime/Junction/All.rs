//! # LibraryStore::Runtime::Junction::All: resolve every need against the store, reading the artefact table once

/// Resolve every need against the store, reading the artefact table once.
pub fn Fn(
	Store: &Path,

	Needs: &[Need<'_>],
) -> Result<Board::JunctionBoard, String> {
	let Artefacts = crate::Runtime::Ask::Fn(Store)?;

	let Published = Artefacts.len();

	Ok(Board::JunctionBoard {
		Junctions: {
			let Eliminated: Vec<Junction::JunctionJunction> = Needs
				.iter()
				.map(|Each| Resolve::Fn(Store, &Artefacts, Each))
				.collect();

			Eliminated
		},
		Published,
	})
}

use super::*;
