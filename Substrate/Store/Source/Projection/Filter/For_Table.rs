//! # LibraryStore::Projection::Filter::For_Table

use super::*;

/// One table's filters, ordered by `ID`.
pub fn Fn(
	Store:&std::path::Path,

	Table:&str,
) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Table == Table,
		|Each| Each.ID.clone(),
	))
}
