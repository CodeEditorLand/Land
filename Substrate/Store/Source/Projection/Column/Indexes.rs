//! # LibraryStore::Projection::Column::Indexes: fold `Primary`/`Unique` columns into index declarations, ordered by `Table` then `Name`

/// Fold `Primary`/`Unique` columns into index declarations, ordered by
/// `Table` then `Name`.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Index>, String> {
	let Row = Read(Store)?;

	let mut Out: Vec<Index> = Vec::new();

	for Each in &Row {
		if Each.Primary {
			Out.push(Index {
				Columns: vec![Each.Name.clone()],
				Name: format!("{}/Primary", Each.Table),
				Table: Each.Table.clone(),
				Unique: true,
			});
		}

		if Each.Unique && !Each.Primary {
			Out.push(Index {
				Columns: vec![Each.Name.clone()],
				Name: format!("{}/Unique/{}", Each.Table, Each.Name),
				Table: Each.Table.clone(),
				Unique: true,
			});
		}
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		(Each.Table.clone(), Each.Name.clone())
	});

	Ok(Out)
}

use super::*;
