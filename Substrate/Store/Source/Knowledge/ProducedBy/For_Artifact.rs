//! # LibraryStore::Knowledge::ProducedBy::For_Artifact: the producer edges of one artefact, ordered by `ID`

/// The producer edges of one artefact, ordered by `ID`.
pub fn Fn(
	Store: &std::path::Path,

	Artifact: &str,
) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Artifact == Artifact)
		.collect();

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
