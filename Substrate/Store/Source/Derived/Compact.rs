//! # LibraryStore::Derived::Compact: schedule redb compaction by reclaimable free pages
//!
//! ## Contract
//!
//! - `Measure::Fn` measures one database's file length and redb page usage
//!   through one empty aborted write transaction (never a commit or row
//!   change); `Usage::CompactUsage` derives estimated reclaimable free bytes,
//!   free-page ratio and write amplification in basis points.
//! - `Evaluate::Fn(<Store>, <Policy>)` is the read-only scheduler decision:
//!   `Compact` only when reclaimable bytes, free-page ratio and write
//!   amplification all pass the policy; every other `Reason` names why freed
//!   pages stay in-file for redb reuse or why a no-op result is not repeated.
//! - `Schedule::Fn(<Store>, <Label>, <Policy>)` evaluates and, only for an
//!   eligible database, opens the single-writer handle through
//!   `Tabular::Storage::Open::Access::Write` and calls redb
//!   `Database::compact(CompactionMode::Balanced)`; an absent database is
//!   `Ok(Reason::Absent)` and creates nothing; a failed compaction is `Err`.
//! - `Fn(<Store>) -> Result<bool, String>` is the default-policy entry: it
//!   refuses an absent store, schedules with label `store` and returns whether
//!   compaction made progress (`false` when skipped or no progress was made).
//! - `Metrics::Snapshot()` and `Metrics::Last(<Store>)` expose process-local
//!   scheduler counters and the last verdict per database, mirrored into
//!   `Hosted::Cache::Metrics::Shared()`; `Outcome::Line()` is the tab-free
//!   why-compacted observability line.
//!
//! ## Limits
//!
//! - redb 5.0.1 exposes database-wide stats and database-wide compaction only;
//!   the scheduler granularity is one redb database (a store or a shard
//!   database), never one table inside a shared file.
//! - Balanced compaction only (relocates pages and truncates trailing free
//!   space); table packing (`CompactionMode::Maximum`) stays out of scope to
//!   preserve task-394/396/401 semantics.
//! - Reclaimable bytes are an estimate from allocated pages and file length;
//!   reclaimed bytes are measured from the file length before and after.
//! - redb's `DatabaseStats` walks every table's btree, so each evaluation pays
//!   one read-only stats pass; below-threshold and no-op databases never open
//!   the writer or call compaction.
//! - The metrics registry is process-local and keyed by the path as given; it
//!   is observability state, never durable store content.

pub mod Decision;

pub mod Evaluate;

pub mod Measure;

pub mod Metrics;

pub mod Outcome;

pub mod Policy;

pub mod Schedule;

pub mod Usage;

/// Compact the store file under the default scheduler policy.
pub fn Fn(Store:&Path) -> Result<bool, String> {

	if !Store.is_file() {
		return Err(format!(
			"store absent: `{}` - nothing to compact",

			Store.display()
		));
	}

	let Outcome = Schedule::Fn(Store, "store", &Policy::Default())?;

	Ok(Outcome.Compacted)
}

use std::path::Path;
