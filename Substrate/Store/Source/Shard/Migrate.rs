//! # LibraryStore::Shard::Migrate: adopt shard manifests on an existing store
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<usize, String>` seals every shard manifest in one
//!   transaction on an existing store without rewriting any row, and returns
//!   how many manifests were written.
//! - Refuses an absent store by name; a store already carrying current
//!   manifests writes nothing (`Ok(0)`), so the migration is idempotent.
//!
//! ## Limits
//!
//! - Does not change table layout, keys or rows; it only adds the shard
//!   manifest metadata rows over the existing families.

/// Seal every shard manifest on an existing store.
pub fn Fn(Store:&Path) -> Result<usize, String> {

	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing to migrate",

			Store.display()
		));
	}

	super::Seal::All::Fn(Store)
}

use std::path::Path;
