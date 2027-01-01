//! # LibraryStore::Cache::FactScan::Shard::Compact: per-shard compaction through the shared scheduler
//!
//! ## Contract
//!
//! - `One(<Configuration>, <Shard>) -> Result<bool, String>`: when the shard
//!   database exists, calls `Derived::Compact::Schedule::Fn(<shard path>,
//!   "fact-cache/<shard>", &Policy::Default())` and returns whether compaction
//!   made progress; an absent shard database is `Ok(false)` and creates
//!   nothing. The scheduler applies the reclaimable-bytes, free-page ratio and
//!   write-amplification thresholds, skips no-op compactions and records
//!   why-compacted metrics per shard path; `Shard::Metrics::Compaction` records
//!   the per-shard verdict (compacted/skipped/no-progress/failed and reclaimed
//!   bytes).
//! - `Fn(<Configuration>, <Removed>) -> Result<usize, String>`: schedules only
//!   the shards whose name is in `Removed` (a shard that removed records in
//!   this pass) or, when the total size of all existing shard databases exceeds
//!   `Legacy_Bloat_Multiple` times `Max_Bytes`, every existing shard (the
//!   scheduler still skips shards without enough reclaimable free bytes). Every
//!   other existing shard is untouched and recorded as per-shard skipped; a
//!   failing shard is recorded failed + isolated while the other candidate
//!   shards still run, then reported. Returns the number of shards whose
//!   compaction made progress.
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
pub const Legacy_Bloat_Multiple: u64 = 2;

/// Compact one shard database through the shared scheduler when it exists.
pub fn One(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Shard: super::FactScanShard,
) -> Result<bool, String> {
	let Shard_Configuration = super::Configuration::Fn(Configuration, Shard);

	let Path = super::super::Path::Fn(&Shard_Configuration);

	if !Path.is_file() {
		return Ok(false);
	}

	let Label = super::Metrics::Label(Shard);

	let Outcome = match crate::Derived::Compact::Schedule::Fn(
		&Path,
		&Label,
		&crate::Derived::Compact::Policy::Default(),
	) {
		Ok(Outcome) => Outcome,

		Err(Why) => {
			super::Metrics::Compaction(Shard, Compaction_Verdict::Failed, 0, 0);

			return Err(Why);
		},
	};

	let Verdict = if Outcome.Compacted {
		Compaction_Verdict::Compacted
	} else if Outcome.Reason == Reason::No_Progress {
		Compaction_Verdict::No_Progress
	} else if Outcome.Reason == Reason::Failed {
		Compaction_Verdict::Failed
	} else {
		Compaction_Verdict::Skipped
	};

	super::Metrics::Compaction(
		Shard,
		Verdict,
		Outcome.Before.Reclaimable_Bytes,
		Outcome.Reclaimed_Bytes,
	);

	Ok(Outcome.Compacted)
}

/// Compact only the shards with removals or a bloated shard cache through the
/// shared scheduler.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Removed: &BBTreeSet<super::FactScanShard>,
) -> Result<usize, String> {
	let mut Total_File: u64 = 0;

	for Shard in super::All::Fn() {
		let Shard_Configuration =
			super::Configuration::Fn(Configuration, Shard);

		let Path = super::super::Path::Fn(&Shard_Configuration);

		if let Ok(Metadata) = std::fs::metadata(&Path) {
			if Metadata.is_file() {
				Total_File = Total_File.saturating_add(Metadata.len());
			}
		}
	}

	let Bloated = Configuration.Max_Bytes > 0
		&& Total_File
			> Configuration.Max_Bytes.saturating_mul(Legacy_Bloat_Multiple);

	let mut Compacted = 0usize;

	let mut Errors: Vec<String> = Vec::new();

	for Shard in super::All::Fn() {
		let Shard_Configuration =
			super::Configuration::Fn(Configuration, Shard);

		let Path = super::super::Path::Fn(&Shard_Configuration);

		if !Path.is_file() {
			continue;
		}

		if !Removed.contains(&Shard) && !Bloated {
			super::Metrics::Compaction(
				Shard,
				Compaction_Verdict::Skipped,
				0,
				0,
			);

			continue;
		}

		match One(Configuration, Shard) {
			Ok(true) => Compacted += 1,

			Ok(false) => {},

			Err(Why) => {
				super::Metrics::Isolated(Shard, 1);

				Errors.push(format!("{}: {Why}", Shard.Name()));
			},
		}
	}

	if Errors.is_empty() { Ok(Compacted) } else { Err(Errors.join("; ")) }
}

use bbtree::unsync::BBTreeSet;
use Hosted::Cache::Metrics::Compaction_Verdict;

use crate::Derived::Compact::Decision::Reason;
