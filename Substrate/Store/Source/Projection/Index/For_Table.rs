//! # LibraryStore::Projection::Index::For_Table: one table's indexes, ordered by `Name`

/// One table's indexes, ordered by `Name`.
pub fn Fn(Store: &std::path::Path, Table: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Table == Table,
		|Each| Each.Name.clone(),
	))
}

use super::*;
