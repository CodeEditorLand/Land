//! # LibraryStore::Projection::View::Refresh: recompute one view's snapshot from its declared `Reads` only; a read that names a table no family owns is refused by name

/// Recompute one view's snapshot from its declared `Reads` only; a read that
/// names a table no family owns is refused by name.
pub fn Fn(Store: &std::path::Path, ID: &str) -> Result<Snapshot, String> {
	let View = crate::Foundation::Family::Read_Row::Fn::<Type>(
		Store,
		Tabular::Storage::Table::Foundation::Store::View::Const,
		ID,
	)?
	.ok_or_else(|| format!("unknown view `{ID}`"))?;

	Snapshot_Of::Fn(Store, &View)
}

use super::*;
