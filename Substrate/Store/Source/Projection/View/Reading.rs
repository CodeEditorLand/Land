//! # LibraryStore::Projection::View::Reading: the views that read one table, ordered by `ID`: the set an incremental refresh recomputes when that table changes (a transaction's

/// The views that read one table, ordered by `ID`: the set an incremental
/// refresh recomputes when that table changes (a transaction's write-set maps
/// to the views reading those tables).
pub fn Fn(Store: &std::path::Path, Table: &str) -> Result<Vec<Type>, String> {
	Ok(crate::Foundation::Family::Select::Fn(
		Read(Store)?,
		|Each| Each.Reads.iter().any(|Read| Read == Table),
		|Each| Each.ID.clone(),
	))
}

use super::*;
