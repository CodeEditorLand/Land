//! # LibraryStore::Projection::View::For_Element: one Element's views, ordered by `ID`

/// One Element's views, ordered by `ID`.
pub fn Fn(Store: &std::path::Path, Element: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Element == Element,
		|Each| Each.ID.clone(),
	))
}

use super::*;
