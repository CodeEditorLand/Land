//! # LibraryStore::Cache::FactScan::Shard::Metrics: per-shard fact-cache metrics recording
//!
//! ## Contract
//!
//! - `Label(<Shard>) -> String`: the one shard label used by per-shard
//!   compaction/GC/migration counters and scheduler reports
//!   (`fact-cache/<shard>`).
//! - `Compaction(<Shard>, <Verdict>, <Reclaimable_Bytes>, <Reclaimed_Bytes>)`:
//!   records one per-shard compaction decision in
//!   `Hosted::Cache::Metrics::Shard(<Label>)` (compacted/skipped/no-progress/
//!   failed/reclaimed). The global compaction counters are recorded by the
//!   shared `Derived::Compact::Schedule` owner, never twice here.
//! - `Garbage(<Shard>, <Removed>, <Errors>)`: records per-shard GC removals/
//!   errors and adds the same totals to `Hosted::Cache::Metrics::Shared()`.
//! - `Migration(<Shard>, <Migrated>, <Kept>, <Undecodable>, <Rolled_Back>)` and
//!   `Migration_Repair(<Shard>, <Index_Repaired>, <Index_Removed>,
//!   <Manifest_Repaired>)`: record per-shard migration/rollback/repair counts
//!   and add the same totals to the shared aggregate counters.
//! - `Isolated(<Shard>, <Count>)`: records shard errors isolated while other
//!   shards continued, per shard and in the shared aggregate.
//!
//! ## Limits
//!
//! - Per-shard `Compaction_Skipped` also counts existing shards that
//!   `Shard::Compact::Fn` did not select (no removals/bloat); the aggregate
//!   `Hosted::Cache::Metrics::Shared()` compaction counters count scheduler
//!   evaluations only.
//! - Process-local counters only; a fresh process starts at zero.

/// The one label of a source-group shard in metrics and scheduler reports.
pub fn Label(Shard: super::FactScanShard) -> String {
	format!("fact-cache/{}", Shard.Name())
}

/// Record one per-shard compaction decision (global counters are owned by the
/// scheduler).
pub fn Compaction(
	Shard: super::FactScanShard,

	Verdict: Hosted::Cache::Metrics::Compaction_Verdict,

	Reclaimable_Bytes: u64,

	Reclaimed_Bytes: u64,
) {
	Hosted::Cache::Metrics::Shard(&Label(Shard)).Compaction(
		Verdict,
		Reclaimable_Bytes,
		Reclaimed_Bytes,
	);
}

/// Record one shard's garbage-collection removals and errors.
pub fn Garbage(Shard: super::FactScanShard, Removed: u64, Errors: u64) {
	Hosted::Cache::Metrics::Shard(&Label(Shard)).Garbage(Removed, Errors);

	Hosted::Cache::Metrics::Shared().Garbage(Removed, Errors);
}

/// Record one shard's legacy-migration and rollback counts.
pub fn Migration(
	Shard: super::FactScanShard,

	Migrated: u64,

	Kept: u64,

	Undecodable: u64,

	Rolled_Back: u64,
) {
	Hosted::Cache::Metrics::Shard(&Label(Shard)).Migration(
		Migrated,
		Kept,
		Undecodable,
		Rolled_Back,
	);

	Hosted::Cache::Metrics::Shared().Migration(
		Migrated,
		Kept,
		Undecodable,
		Rolled_Back,
	);
}

/// Record one shard's migration verification/repair counts.
pub fn Migration_Repair(
	Shard: super::FactScanShard,

	Index_Repaired: u64,

	Index_Removed: u64,

	Manifest_Repaired: u64,
) {
	Hosted::Cache::Metrics::Shard(&Label(Shard)).Migration_Repair(
		Index_Repaired,
		Index_Removed,
		Manifest_Repaired,
	);

	Hosted::Cache::Metrics::Shared().Migration_Repair(
		Index_Repaired,
		Index_Removed,
		Manifest_Repaired,
	);
}

/// Record isolated shard errors while other shards continued.
pub fn Isolated(Shard: super::FactScanShard, Count: u64) {
	Hosted::Cache::Metrics::Shard(&Label(Shard)).Isolated(Count);

	Hosted::Cache::Metrics::Shared().Isolated(Count);
}
