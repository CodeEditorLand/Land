//! # LibraryStore::Projection::View::For_Element

use super::*;

/// One Element's views, ordered by `ID`.
pub fn Fn(
	Store:&std::path::Path,

	Element:&str,
) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Element == Element,
		|Each| Each.ID.clone(),
	))
}
