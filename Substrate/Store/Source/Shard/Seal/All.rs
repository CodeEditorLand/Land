//! # LibraryStore::Shard::Seal::All: seal every shard manifest in one store transaction; returns how many manifests changed

/// Seal every shard manifest in one store transaction; returns how many
/// manifests changed. Joins an active transaction when one exists.
pub fn Fn(Store: &Path) -> Result<usize, String> {
	crate::Foundation::Family::Txn::Fn(Store, || {
		let mut Changed = 0usize;

		for Shard in super::super::All::Fn() {
			if super::Fn(Store, Shard)? {
				Changed += 1;
			}
		}

		Ok(Changed)
	})
}

use std::path::Path;
