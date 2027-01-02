//! # LibraryStore::Projection::Listener::For_Table: the listeners on one table, ordered by `ID`

/// The listeners on one table, ordered by `ID`.
pub fn Fn(Store: &std::path::Path, Table: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Table == Table,
		|Each| Each.ID.clone(),
	))
}

use super::*;
