//! # LibraryStore::Projection::Column::Columns: one table's columns, ordered by `Position` then `Name`

/// One table's columns, ordered by `Position` then `Name`.
pub fn Fn(Store: &std::path::Path, Table: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Table == Table,
		|Each| (Each.Position, Each.Name.clone()),
	))
}

use super::*;
