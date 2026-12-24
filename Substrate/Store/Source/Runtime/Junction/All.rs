//! # LibraryStore::Runtime::Junction::All

/// Resolve every need against the store, reading the artefact table once.
pub fn Fn(Store:&Path, Needs:&[Need<'_>]) -> Result<Board::Struct, String> {
	let Artefacts = crate::Runtime::Ask::Fn(Store)?;

	let Published = Artefacts.len();

	let Junctions:Vec<Junction::Struct> =
		Needs.iter().map(|Each| Resolve::Fn(Store, &Artefacts, Each)).collect();

	Ok(Board::Struct { Junctions, Published })
}

use super::*;
