//! # LibraryStore::Build::Freeze::For_Variant: one variant's freezes, ordered by `ID`

/// One variant's freezes, ordered by `ID`.
pub fn Fn(Store: &std::path::Path, Variant: &str) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = Read(Store)?
		.into_iter()
		.filter(|Each| Each.Variant == Variant)
		.collect();

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Ok(Out)
}

use super::*;
