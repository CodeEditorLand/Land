//! # LibraryStore::Runtime::Junction::All

/// Resolve every need against the store, reading the artefact table once.
pub fn Fn(Store:&Path, Needs:&[Need<'_>]) -> Result<Board::Struct, String> {

	let Artefacts = crate::Runtime::Ask::Fn(Store)?;

	let Published = Artefacts.len();

	Ok(Board::Struct {
		Junctions:{
			let Eliminated:Vec<Junction::Struct> = Needs
				.iter()
				.map(|Each| Resolve::Fn(Store, &Artefacts, Each))
				.collect();

			Eliminated
		},
		Published,
	})
}

use super::*;
