//! # LibraryStore::Cache::FactScan::Garbage_Collect: remove unreferenced current-generation records
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Keep>, <Limit>) -> Result<usize, String>`: when the
//!   cache database exists and `Keep` is non-empty, opens the strict
//!   single-writer session, removes valid current-generation records whose key
//!   is not in `Keep` through `Session::Collect_Garbage` in bounded write
//!   chunks, drops the session and schedules compaction through `Compact::Fn`
//!   when at least one record was removed; returns the number removed. An
//!   absent database or an empty `Keep` is `Ok(0)` and creates nothing.
//! - `Keep` is the complete live-key set of the producer for this database
//!   (manifest key, per-file index keys and live contribution/symbol keys).
//!   Stale-generation records, corrupt/foreign/raw bytes are left to `Prune`
//!   and the byte budget; only a well-formed envelope whose stored `Version`
//!   equals `Configuration.Version` and whose key is not in `Keep` is removed.
//! - `MUST` never delete a key in `Keep`; deletion is idempotent and resumable:
//!   an interrupted or limited pass leaves only unreferenced records for the
//!   next call and never touches a live record. A failed open or chunk commit
//!   is reported to the caller, which counts it as a cache error.
//!
//! ## Limits
//!
//! - One key-only table scan per call (no payload decode); `Limit > 0` bounds
//!   removals per call, `0` removes every candidate in `Batch_Records` chunks
//!   (256 when that bound is disabled).
//! - Per-source-group ready: one database/configuration per call; a sharded
//!   cache runs GC per shard with that shard's `Keep` set.

/// Remove unreferenced current-generation records, then schedule compaction.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Keep: &bbtree::unsync::BBTreeSet<String>,

	Limit: usize,
) -> Result<usize, String> {
	if Keep.is_empty() || !super::Path::Fn(Configuration).is_file() {
		return Ok(0);
	}

	let Session = super::Session::Open(Configuration)?;

	let Removed = Session.Collect_Garbage(Keep, Limit)?;

	drop(Session);

	if Removed > 0 {
		super::Compact::Fn(Configuration)?;
	}

	Ok(Removed)
}
