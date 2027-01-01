//! # LibraryStore::Cache::FactScan::Shard::Garbage_Collect: per-shard unreferenced-record GC
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Keep>, <Limit>) -> Result<usize, String>`: `Keep` is
//!   the per-shard live-key map (`BBTreeMap<Enum, BBTreeSet<String>>`); for
//!   each shard with a non-empty keep set and an existing shard database, opens
//!   that shard strictly, runs `Session::Collect_Garbage` in bounded chunks,
//!   drops the session and schedules compaction for that shard only when it
//!   removed records. Returns the total removed. An empty map, empty sets or
//!   absent shards are `Ok(0)` and create nothing; the legacy database is
//!   adopted first when present.
//! - `Global(<Configuration>, <Keep>, <Limit>) -> Result<usize, String>`: the
//!   same GC with one global live-key superset used for every shard database.
//! - A shard open/GC/compaction error is collected while the other shards still
//!   run and then reported, so a corrupt or locked shard skips only itself;
//!   `Shard::Metrics::Garbage` records each shard's removals/errors and
//!   `Shard::Metrics::Isolated` records the isolated shard errors.
//!
//! ## Limits
//!
//! - Stale-generation, corrupt, foreign and raw records stay for `Prune` and
//!   the byte budget; `Limit > 0` caps the total removals across shards.

fn Clean(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,

	Keep: &BBTreeSet<String>,

	Limit: usize,
) -> Result<usize, String> {
	if Keep.is_empty() {
		return Ok(0);
	}

	let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

	let Path = super::super::Path::Fn(&Shard_Configuration);

	if !Path.is_file() {
		return Ok(0);
	}

	let Session = super::super::Session::Open(&Shard_Configuration)?;

	let Removed = Session.Collect_Garbage(Keep, Limit)?;

	drop(Session);

	if Removed > 0 {
		let _ = super::Compact::One(Configuration, Shard)?;
	}

	Ok(Removed)
}

/// Remove unreferenced records per shard using each shard's own live-key set.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Keep: &BBTreeMap<super::FactScanShard, BBTreeSet<String>>,

	Limit: usize,
) -> Result<usize, String> {
	if Keep.values().all(|Each| Each.is_empty()) {
		return Ok(0);
	}

	let _ = super::Migrate::Fn(Configuration)?;

	if !super::Present::Fn(Configuration) {
		return Ok(0);
	}

	let mut Removed = 0usize;

	let mut Errors: Vec<String> = Vec::new();

	for Shard in super::All::Fn() {
		if Limit > 0 && Removed >= Limit {
			break;
		}

		let Some(Shard_Keep) = Keep.get(&Shard) else {
			continue;
		};

		let Remaining = if Limit > 0 { Limit - Removed } else { 0 };

		match Clean(Configuration, Shard, Shard_Keep, Remaining) {
			Ok(Count) => {
				super::Metrics::Garbage(Shard, Count as u64, 0);

				Removed = Removed.saturating_add(Count);
			},

			Err(Why) => {
				super::Metrics::Garbage(Shard, 0, 1);

				super::Metrics::Isolated(Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	if Errors.is_empty() { Ok(Removed) } else { Err(Errors.join("; ")) }
}

/// Remove unreferenced records using one global live-key superset for every
/// shard.
pub fn Global(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Keep: &BBTreeSet<String>,

	Limit: usize,
) -> Result<usize, String> {
	if Keep.is_empty() {
		return Ok(0);
	}

	let _ = super::Migrate::Fn(Configuration)?;

	if !super::Present::Fn(Configuration) {
		return Ok(0);
	}

	let mut Removed = 0usize;

	let mut Errors: Vec<String> = Vec::new();

	for Shard in super::All::Fn() {
		if Limit > 0 && Removed >= Limit {
			break;
		}

		let Remaining = if Limit > 0 { Limit - Removed } else { 0 };

		match Clean(Configuration, Shard, Keep, Remaining) {
			Ok(Count) => {
				super::Metrics::Garbage(Shard, Count as u64, 0);

				Removed = Removed.saturating_add(Count);
			},

			Err(Why) => {
				super::Metrics::Garbage(Shard, 0, 1);

				super::Metrics::Isolated(Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	if Errors.is_empty() { Ok(Removed) } else { Err(Errors.join("; ")) }
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
