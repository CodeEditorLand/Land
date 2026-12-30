//! # LibraryStore::Cache::FactScan::Shard::Prune: bounded prune of every shard database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: when no shard
//!   database and no legacy database exists, returns `Ok(0)` and creates
//!   nothing; when the legacy database exists it is adopted through
//!   `Migrate::Fn` first. Opens the sharded cache strictly, runs
//!   `Session::Prune_Each(Max_Bytes, Clock)` so each shard gets its proportional
//!   budget (total retained record bytes at most `Max_Bytes`) and stale
//!   generations are evicted per shard, drops the session and schedules
//!   compaction only for shards that removed records; returns the total removed.
//! - `MUST` not create a shard database when neither legacy nor shard
//!   databases exist.
//!
//! ## Limits
//!
//! - A concurrent writer holding any shard refuses the strict open and returns
//!   the error to the caller; the cache stays advisory.

/// Prune every shard database to the proportional byte budget and compact the
/// shards with removals.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Clock:&dyn Hosted::Time::Clock,
) -> Result<usize, String> {
	let _ = super::Migrate::Fn(Configuration)?;

	if !super::Present::Fn(Configuration) {
		return Ok(0);
	}

	let Session = super::Session::Open(Configuration)?;

	let Removed = Session.Prune_Each(Configuration.Max_Bytes, Clock)?;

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