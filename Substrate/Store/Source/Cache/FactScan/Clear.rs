//! # LibraryStore::Cache::FactScan::Clear: invalidate every cached record
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: when the cache
//!   database exists, commits any buffered session records, removes every
//!   record in one redb write transaction and returns the number removed; an
//!   absent database is `Ok(0)` and creates nothing.
//! - `MUST` treat a failed removal as an error reported to the caller, which
//!   counts it as a cache error; records are advisory, so clearing only costs
//!   recomputation.
//! - `MUST` drop the session and schedule compaction through `Compact::Fn` when
//!   at least one record was removed, so the emptied database reclaims its
//!   freed pages when the scheduler thresholds pass.
//!
//! ## Limits
//!
//! - Clears every producer's records in the configured cache database; keys are
//!   content-addressed, so other producers only pay recomputation.

/// Remove every record of the cache database.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> Result<usize, String> {
	let _Now = Clock.Wall_Millis();

	if !super::Path::Fn(Configuration).is_file() {
		return Ok(0);
	}

	let Session = super::Session::Open(Configuration)?;

	let Removed = Session.Clear()?;

	drop(Session);

	if Removed > 0 {
		super::Compact::Fn(Configuration)?;
	}

	Ok(Removed)
}

use Hosted::Time::Clock::Clock;
