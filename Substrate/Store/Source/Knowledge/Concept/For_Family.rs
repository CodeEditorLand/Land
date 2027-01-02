//! # LibraryStore::Knowledge::Concept::For_Family: the concepts of one family, ordered by `ID`

/// The concepts of one family, ordered by `ID`.
pub fn Fn(Store: &std::path::Path, Family: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Family == Family,
		|Each| Each.ID.clone(),
	))
}

use super::*;
