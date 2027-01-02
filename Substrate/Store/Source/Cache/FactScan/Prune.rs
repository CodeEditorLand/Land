//! # LibraryStore::Cache::FactScan::Prune: keep the cache database bounded
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: when the cache
//!   database exists and `Max_Bytes > 0`, removes every record whose envelope
//!   `Version` differs from `Configuration.Version` (stale collector
//!   generations), then removes the oldest remaining records (stored write
//!   timestamp, key as tie-break) until the total record bytes fit `Max_Bytes`;
//!   `Max_Bytes == 0` disables the prune and removes nothing; returns the
//!   number of records removed.
//! - `MUST` return `Ok(0)` and create nothing when the cache database is
//!   absent.
//! - `MUST` commit any buffered session records first, then run the removal in
//!   one redb write transaction on the shared single-writer handle; a
//!   concurrent writer is waited for through the shared
//!   `Tabular::Storage::Open` bounded lock retry.
//! - `MUST` drop the session and schedule compaction through `Compact::Fn` when
//!   at least one record was removed; the scheduler reclaims freed pages when
//!   the thresholds pass and otherwise keeps them in-file for redb reuse.
//!
//! ## Limits
//!
//! - The stored write timestamp is the only age signal; a cache copied from
//!   another tree keeps its timestamps and may evict an old but still-useful
//!   record, which only costs one recomputation.
//! - Stale-generation eviction compares the envelope header `Version` with
//!   `Configuration.Version`; records whose header is not a well-formed
//!   envelope for the key (corrupt, foreign or raw bytes) have no version and
//!   are evicted only by the byte budget.

/// Prune the cache database to its record-byte budget and reclaim freed pages.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> Result<usize, String> {
	if !super::Path::Fn(Configuration).is_file() {
		return Ok(0);
	}

	let Session = super::Session::Open(Configuration)?;

	let Removed = Session.Prune(Configuration.Max_Bytes, Clock)?;

	drop(Session);

	if Removed > 0 {
		super::Compact::Fn(Configuration)?;
	}

	Ok(Removed)
}
