//! # LibraryStore::Cache::FactScan::Shard::Clear: remove every record of every shard database
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Clock>) -> Result<usize, String>`: when no shard
//!   database and no legacy database exists, returns `Ok(0)` and creates
//!   nothing; when the legacy database exists it is adopted through
//!   `Migrate::Fn` first. Each existing shard is opened strictly on its own; a
//!   corrupt, locked or unopenable shard is isolated
//!   (`Shard::Metrics::Isolated`) while the other shards still clear, and its
//!   error is reported at the end. Only shards that removed records are
//!   scheduled through `Shard::Compact::Fn`; returns the total removed.
//!
//! ## Limits
//!
//! - A concurrent writer holding a shard refuses that shard's strict open and
//!   is isolated/reported; the cache stays advisory.

/// Clear every shard database, isolating corrupt/unopenable shards and
/// compacting the shards with removals.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Clock: &dyn Hosted::Time::Clock::Clock,
) -> Result<usize, String> {
	let _Now = Clock.Wall_Millis();

	let _ = super::Migrate::Fn(Configuration)?;

	if !super::Present::Fn(Configuration) {
		return Ok(0);
	}

	let mut Sessions: BBTreeMap<
		super::FactScanShard,
		super::super::Session::FactScanSession,
	> = BBTreeMap::new();

	let mut Errors: Vec<String> = Vec::new();

	for Shard in super::All::Fn() {
		let Shard_Configuration =
			super::Configuration::Fn(Configuration, Shard);

		let Path = super::super::Path::Fn(&Shard_Configuration);

		if !Path.is_file() {
			continue;
		}

		match super::super::Session::Open(&Shard_Configuration) {
			Ok(Session) => {
				Sessions.insert(Shard, Session);
			},

			Err(Why) => {
				super::Metrics::Isolated(Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	let mut Removed = 0usize;

	let mut Mutated: BBTreeSet<super::FactScanShard> = BBTreeSet::new();

	for (Shard, Session) in Sessions.iter() {
		match Session.Clear() {
			Ok(Count) => {
				if Count > 0 {
					Mutated.insert(*Shard);

					Removed = Removed.saturating_add(Count);
				}
			},

			Err(Why) => {
				super::Metrics::Isolated(*Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	drop(Sessions);

	if !Mutated.is_empty() {
		if let Err(Why) = super::Compact::Fn(Configuration, &Mutated) {
			Errors.push(Why);
		}
	}

	if Errors.is_empty() { Ok(Removed) } else { Err(Errors.join("; ")) }
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use Hosted::Time::Clock::Clock;
