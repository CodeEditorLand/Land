//! # LibraryStore::Contract::Selection::Active

/// The active selection, or an explicit error naming the absent row.
pub fn Fn(Store:&std::path::Path) -> Result<Type, String> {

	let Rows = Read(Store)?;

	Rows.into_iter().find(|Each| Each.ID == "Active").ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `Store select <store> \
			 <composition>`",
		)
	})
}

use super::*;
