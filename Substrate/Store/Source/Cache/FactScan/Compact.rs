//! # LibraryStore::Cache::FactScan::Compact: reclaim freed pages in the cache database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> Result<bool, String>`: when the cache database
//!   exists, compacts it through the shared `Derived::Compact` owner (redb
//!   `CompactionMode::Balanced`) and returns whether redb performed a
//!   compaction; an absent database is `Ok(false)` and creates nothing.
//! - `MUST` run only after every session on the database has been dropped:
//!   redb refuses compaction while a read or write transaction is open, and the
//!   shared single-writer open refuses a second writer in the same process.
//!
//! ## Limits
//!
//! - Compaction only moves and packs pages and truncates free space; it never
//!   changes a record or its stored write timestamp.
//! - A failed compaction is a cache error reported to the caller; the cache
//!   stays advisory and the scan never fails because of it.

/// Compact the cache database, reclaiming freed pages.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::Struct,
) -> Result<bool, String> {

	let Path = super::Path::Fn(Configuration);

	if !Path.is_file() {
		return Ok(false);
	}

	crate::Derived::Compact::Fn(&Path)
}
