//! # LibraryStore::Derived::Compact: compact the store file and reclaim free pages
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<bool, String>` MUST refuse an absent store, open it
//!   through the single-writer `Tabular::Storage::Open::Access::Write` owner
//!   and call redb `Database::compact(CompactionMode::Balanced)`; the boolean
//!   is whether redb performed a compaction.
//! - Compaction MUST NOT change any row, metadata row or table content; it only
//!   moves and packs pages and truncates free space.
//!
//! ## Limits
//!
//! - Balanced mode only; a caller needing maximum packing can add a mode
//!   parameter when a measured need exists.
//! - Requires no live transaction; redb refuses compaction while one is open.

/// Compact the store file, reclaiming free pages.
pub fn Fn(Store:&Path) -> Result<bool, String> {

	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing to compact",

			Store.display()
		));
	}

	let mut DB = Tabular::Storage::Open::Access::Write::Fn(Store)?;

	DB.compact(redb::CompactionMode::Balanced)
		.map_err(|Problem| format!("compact store: {Problem}"))
}

use std::path::Path;
