//! # LibraryStore::Derived::Compact::Schedule: evaluate and run one redb compaction
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Label>, <Policy>) -> Result<Outcome::CompactOutcomeRow,
//!   String>`: an absent database is `Ok(Reason::Absent)` and creates nothing;
//!   otherwise it measures through `Evaluate::Fn` (one empty aborted write
//!   transaction for redb's `DatabaseStats`, never a commit), records the skip
//!   outcome when the policy thresholds or no-op suppression refuse compaction,
//!   and only for an eligible database opens the single-writer handle through
//!   `Tabular::Storage::Open::Access::Write` and calls redb
//!   `Database::compact(CompactionMode::Balanced)`.
//! - `Compacted` MUST be true when redb returned `true` or the measured file
//!   length shrank; `Reclaimed_Bytes` MUST be the measured file-length
//!   decrease; a redb `Ok(false)` with no shrink is `Reason::No_Progress`,
//!   which is remembered per path and measured usage so the same state is not
//!   retried.
//! - A failed measurement/evaluation, writer open or compaction MUST record
//!   `Reason::Failed` and return `Err`; every outcome is recorded through
//!   `Metrics::Record`.
//! - `Label` names the caller's database role (`store`, `fact-cache` or a shard
//!   name) and is carried in the outcome and metrics.
//!
//! ## Limits
//!
//! - Balanced mode only; callers must drop any live session or transaction
//!   before calling because redb refuses compaction while one is open.

/// Evaluate and, when the thresholds pass, compact one redb database.
pub fn Fn(
	Store: &Path,

	Label: &str,

	Policy: &Policy::CompactPolicy,
) -> Result<Outcome::CompactOutcomeRow, String> {
	let Decision = match Evaluate::Fn(Store, Policy) {
		Ok(Decision) => Decision,

		Err(Problem) => {
			let Outcome = Outcome::CompactOutcomeRow {
				Path: Store.display().to_string(),

				Label: Label.to_string(),

				Reason: Reason::Failed,

				Compacted: false,

				Reclaimed_Bytes: 0,

				Before: Usage::CompactUsage::default(),

				After: None,
			};

			Metrics::Record(&Outcome);

			return Err(Problem);
		},
	};

	let Path = Store.display().to_string();

	let Label = Label.to_string();

	if !Decision.Compact {
		let Outcome = Outcome::CompactOutcomeRow {
			Path,

			Label,

			Reason: Decision.Reason,

			Compacted: false,

			Reclaimed_Bytes: 0,

			Before: Decision.Usage,

			After: None,
		};

		Metrics::Record(&Outcome);

		return Ok(Outcome);
	}

	let Before = Decision.Usage;

	let mut DB = match Tabular::Storage::Open::Access::Write::Fn(Store) {
		Ok(DB) => DB,

		Err(Problem) => {
			let Outcome = Outcome::CompactOutcomeRow {
				Path,

				Label,

				Reason: Reason::Failed,

				Compacted: false,

				Reclaimed_Bytes: 0,

				Before,

				After: None,
			};

			Metrics::Record(&Outcome);

			return Err(Problem);
		},
	};

	let Relocated = match DB.compact(redb::CompactionMode::Balanced) {
		Ok(Each) => Each,

		Err(Problem) => {
			drop(DB);

			let Outcome = Outcome::CompactOutcomeRow {
				Path,

				Label,

				Reason: Reason::Failed,

				Compacted: false,

				Reclaimed_Bytes: 0,

				Before,

				After: None,
			};

			Metrics::Record(&Outcome);

			return Err(format!("compact store: {Problem}"));
		},
	};

	drop(DB);

	let After = Measure::Fn(Store).ok();

	let Reclaimed_Bytes = After
		.map(|Each| Before.File_Bytes.saturating_sub(Each.File_Bytes))
		.unwrap_or(0);

	let Progress = Relocated || Reclaimed_Bytes > 0;

	let Reason = if Progress { Reason::Compacted } else { Reason::No_Progress };

	let Outcome = Outcome::CompactOutcomeRow {
		Path,

		Label,

		Reason,

		Compacted: Progress,

		Reclaimed_Bytes,

		Before,

		After,
	};

	Metrics::Record(&Outcome);

	Ok(Outcome)
}

use std::path::Path;

use super::{
	Decision::Reason,
	Evaluate,
	Measure,
	Metrics,
	Outcome,
	Policy,
	Usage,
};
