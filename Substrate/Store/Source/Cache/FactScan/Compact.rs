//! # LibraryStore::Cache::FactScan::Compact: reclaim freed pages in the cache database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>) -> Result<bool, String>`: schedules the cache
//!   database through the shared `Derived::Compact::Schedule` owner with label
//!   `fact-cache` and the default scheduler policy (reclaimable-bytes floor,
//!   free-page ratio and write amplification cap) and returns whether
//!   compaction made progress (redb moved pages or the file shrank); an absent
//!   database is `Ok(false)` and creates nothing, and thresholds or no-op
//!   suppression skip the compaction itself (measurement uses one empty
//!   aborted write transaction for redb's `DatabaseStats`).
//! - `MUST` run only after every session on the database has been dropped: redb
//!   refuses compaction while a read or write transaction is open, and the
//!   shared single-writer open refuses a second writer in the same process.
//! - `MUST` record the why-compacted verdict in `Derived::Compact::Metrics` and
//!   the aggregate `Hosted::Cache::Metrics` counters with label `fact-cache`;
//!   per-shard rows under `fact-cache/<shard>` are recorded by the sharded
//!   `Shard::Compact` owner.
//!
//! ## Limits
//!
//! - Compaction only relocates pages and truncates trailing free space in
//!   Balanced mode; it never changes a record or its stored write timestamp.
//! - A failed compaction is a cache error reported to the caller; the cache
//!   stays advisory and the scan never fails because of it.

/// Compact the cache database, reclaiming freed pages when the scheduler allows
/// it.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::FactScanConfigurationRow,
) -> Result<bool, String> {

	let Path = super::Path::Fn(Configuration);

	let Outcome = crate::Derived::Compact::Schedule::Fn(
		&Path,

		"fact-cache",

		&crate::Derived::Compact::Policy::Default(),
	)?;

	Ok(Outcome.Compacted)
}
