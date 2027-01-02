//! # LibraryStore::Contract::Selection::Active: the active selection, or an explicit error naming the absent row

/// The active selection, or an explicit error naming the absent row.
pub fn Fn(Store: &std::path::Path) -> Result<Type, String> {
	crate::Foundation::Family::Read_Row::Fn::<Type>(
		Store,
		Tabular::Storage::Table::Structure::Flow::Selection::Const,
		"Active",
	)?
	.ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `Store select <store> \
			 <composition>`",
		)
	})
}

use super::*;
