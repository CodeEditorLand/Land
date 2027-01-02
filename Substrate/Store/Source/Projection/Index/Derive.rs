//! # LibraryStore::Projection::Index::Derive: derive indexes from the `Column` flags via `Column::Indexes`

/// Derive indexes from the `Column` flags via `Column::Indexes`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let mut Out: Vec<Type> = crate::Projection::Column::Indexes::Fn(Store)?
		.into_iter()
		.map(|Each| {
			Type {
				Columns: Each.Columns,
				Name: Each.Name,
				Table: Each.Table,
				Unique: Each.Unique,
			}
		})
		.collect();

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.Name.clone());

	Ok(Out)
}

use super::*;
