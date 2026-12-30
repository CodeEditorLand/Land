//! # LibraryStore::Cache::FactScan::Shard::Compact: per-shard compaction through the shared scheduler
//!
//! ## Contract
//!
//! - `One(<Configuration>, <Shard>) -> Result<bool, String>`: when the shard
//!   database exists, calls
//!   `Derived::Compact::Schedule::Fn(<shard path>, "fact-cache/<shard>",
//!   &Policy::Default())` and returns whether compaction made progress; an
//!   absent shard database is `Ok(false)` and creates nothing. The scheduler
//!   applies the reclaimable-bytes, free-page ratio and write-amplification
//!   thresholds, skips no-op compactions and records why-compacted metrics per
//!   shard path.
//! - `Fn(<Configuration>, <Removed>) -> Result<usize, String>`: schedules only
//!   the shards whose name is in `Removed` (a shard that removed records in
//!   this pass) or, when the total size of all existing shard databases exceeds
//!   `Legacy_Bloat_Multiple` times `Max_Bytes`, every existing shard (the
//!   scheduler still skips shards without enough reclaimable free bytes). Every
//!   other shard is untouched. Returns the number of shards whose compaction
//!   made progress.
//! - The single-database `Cache::FactScan::Compact::Fn` is the same scheduler
//!   behind one shard configuration; the sharded owner calls `Schedule::Fn`
//!   directly so each shard carries its own path and label.
//!
//! ## Limits
//!
//! - A scheduler refusal or compaction error is returned to the caller, which
//!   counts it as a cache error; earlier shards may already have compacted.
//! - The total-file bloat check is a trigger heuristic only; the scheduler
//!   still refuses shards without enough reclaimable free bytes.

/// Multiple of `Max_Bytes` above which the total size of the shard databases
/// is treated as legacy bloat and scheduled even without removals.
pub const Legacy_Bloat_Multiple:u64 = 2;

/// Compact one shard database through the shared scheduler when it exists.
pub fn One(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Shard:super::Enum,
) -> Result<bool, String> {
	let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

	let Path = super::super::Path::Fn(&Shard_Configuration);

	if !Path.is_file() {
		return Ok(false);
	}

	let Label = format!("fact-cache/{}", Shard.Name());

	let Outcome = crate::Derived::Compact::Schedule::Fn(
		&Path,

		&Label,

		&crate::Derived::Compact::Policy::Default(),
	)?;

	Ok(Outcome.Compacted)
}

/// Compact only the shards with removals or a bloated shard cache through the
/// shared scheduler.
pub fn Fn(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Removed:&BBTreeSet<super::Enum>,
) -> Result<usize, String> {
	let mut Total_File:u64 = 0;

	for Shard in super::All::Fn() {
		let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

		let Path = super::super::Path::Fn(&Shard_Configuration);

		if let Ok(Metadata) = std::fs::metadata(&Path) {
			if Metadata.is_file() {
				Total_File = Total_File.saturating_add(Metadata.len());
			}
		}
	}

	let Bloated = Configuration.Max_Bytes > 0
		&& Total_File
			> Configuration
				.Max_Bytes
				.saturating_mul(Legacy_Bloat_Multiple);

	let mut Compacted = 0usize;

	for Shard in super::All::Fn() {
		let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

		let Path = super::super::Path::Fn(&Shard_Configuration);

		if !Path.is_file() {
			continue;
		}

		if !Removed.contains(&Shard) && !Bloated {
			continue;
		}

		if One(Configuration, Shard)? {
			Compacted += 1;
		}
	}

	Ok(Compacted)
}

use bbtree::unsync::BBTreeSet;