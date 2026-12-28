//! # LibraryStore::Projection::View::Refresh

/// Recompute one view's snapshot from its declared `Reads` only; a read that
/// names a table no family owns is refused by name.
pub fn Fn(Store:&std::path::Path, ID:&str) -> Result<Snapshot, String> {

	let View = Read(Store)?
		.into_iter()
		.find(|Each| Each.ID == ID)
		.ok_or_else(|| format!("unknown view `{ID}`"))?;

	Snapshot_Of::Fn(Store, &View)
}

use super::*;
