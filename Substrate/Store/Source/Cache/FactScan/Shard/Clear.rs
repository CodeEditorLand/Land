//! # LibraryStore::Cache::FactScan::Shard::Clear: remove every record of every shard database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: when no shard
//!   database and no legacy database exists, returns `Ok(0)` and creates
//!   nothing; when the legacy database exists it is adopted through
//!   `Migrate::Fn` first. Opens the sharded cache strictly, clears every shard
//!   through `Session::Clear_Each`, drops the session and schedules compaction
//!   only for shards that removed records; returns the total removed.
//! - A read-only shard refuses the whole clear before any shard is cleared.
//!
//! ## Limits
//!
//! - A concurrent writer holding any shard refuses the strict open and returns
//!   the error to the caller.

/// Clear every shard database and compact the shards with removals.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Clock:&dyn Hosted::Time::Clock,
) -> Result<usize, String> {
	let _Now = Clock.Wall_Millis();

	let _ = super::Migrate::Fn(Configuration)?;

	if !super::Present::Fn(Configuration) {
		return Ok(0);
	}

	let Session = super::Session::Open(Configuration)?;

	let Removed = Session.Clear_Each()?;

	drop(Session);

	let Mutated:BBTreeSet<super::Enum> = Removed
		.iter()
		.filter(|(_, Count)| **Count > 0)
		.map(|(Shard, _)| *Shard)
		.collect();

	if !Mutated.is_empty() {
		let _ = super::Compact::Fn(Configuration, &Mutated)?;
	}

	Ok(Removed.values().copied().sum())
}

use bbtree::unsync::BBTreeSet;