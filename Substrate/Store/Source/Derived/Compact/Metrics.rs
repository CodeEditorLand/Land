//! # LibraryStore::Derived::Compact::Metrics: process-local scheduler counters and last verdict per database
//!
//! ## Contract
//!
//! - The registry is one process-local `OnceLock<Mutex<BBTreeMap<String,
//!   State>>>` keyed by the database path display string as given to the
//!   scheduler; it owns per-database evaluation, progress, no-progress, skip,
//!   failure and reclaimed-byte totals, the last outcome and the measured usage
//!   that last produced a redb no-progress result.
//! - `Suppressed(<Store>, <Usage>)`: whether the same measured usage already
//!   produced a redb no-progress result for that path.
//! - `Record(<Outcome>)`: updates the per-database state and mirrors the
//!   verdict into `Hosted::Cache::Metrics::Shared()` so shared cache metrics
//!   expose why each database was or was not compacted.
//! - `Snapshot() -> Struct`: aggregate counters plus the last outcome per
//!   database sorted by path; `Line()` renders one tab-free aggregate line and
//!   `Last(<Store>)` returns one database's last outcome for why-compacted
//!   observability.
//!
//! ## Limits
//!
//! - Process-local observability state, never persisted in the store or cache
//!   database; it does not change rows or record identity.

/// Process-local scheduler counters and last outcomes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactMetricsRow {
	/// Total scheduler evaluations recorded.
	pub Evaluations: u64,

	/// Evaluations where compaction made progress.
	pub Compacted: u64,

	/// Evaluations where redb made no progress and the file did not shrink.
	pub No_Progress: u64,

	/// Evaluations skipped by thresholds, no-op suppression or absence.
	pub Skipped: u64,

	/// Evaluations that failed to open or compact.
	pub Failed: u64,

	/// Total measured file bytes reclaimed by compaction.
	pub Reclaimed_Bytes: u64,

	/// Last outcome per database path, sorted by path.
	pub Last: Vec<Outcome::CompactOutcomeRow>,
}

impl CompactMetricsRow {
	/// One tab-free aggregate `key=value` line.
	pub fn Line(&self) -> String {
		format!(
			"evaluations={} compactions={} no_progress={} skipped={} failed={} reclaimed_bytes={} databases={}",
			self.Evaluations,
			self.Compacted,
			self.No_Progress,
			self.Skipped,
			self.Failed,
			self.Reclaimed_Bytes,
			self.Last.len(),
		)
	}
}

#[derive(Default)]
struct State {
	Evaluations: u64,

	Compacted: u64,

	No_Progress: u64,

	Skipped: u64,

	Failed: u64,

	Reclaimed_Bytes: u64,

	Last: Option<Outcome::CompactOutcomeRow>,

	Last_No_Progress: Option<Usage::CompactUsage>,
}

fn Registry() -> &'static Mutex<BBTreeMap<String, State>> {
	static Registry: OnceLock<Mutex<BBTreeMap<String, State>>> =
		OnceLock::new();

	Registry.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Whether the same measured usage already produced a redb no-progress result.
pub fn Suppressed(Store: &Path, Usage: &Usage::CompactUsage) -> bool {
	let Guard =
		Registry().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Key = Store.display().to_string();

	Guard.get(&Key).is_some_and(|Each| Each.Last_No_Progress == Some(*Usage))
}

/// Record one scheduler outcome in the per-path state and the shared cache
/// metrics.
pub fn Record(Outcome: &Outcome::CompactOutcomeRow) {
	let Kind = if Outcome.Reason == Reason::Failed {
		Compaction_Verdict::Failed
	} else if Outcome.Compacted {
		Compaction_Verdict::Compacted
	} else if Outcome.Reason == Reason::No_Progress {
		Compaction_Verdict::No_Progress
	} else {
		Compaction_Verdict::Skipped
	};

	{
		let mut Guard =
			Registry().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let State =
			Guard.entry(Outcome.Path.clone()).or_insert_with(State::default);

		State.Evaluations = State.Evaluations.saturating_add(1);

		State.Reclaimed_Bytes =
			State.Reclaimed_Bytes.saturating_add(Outcome.Reclaimed_Bytes);

		match Kind {
			Compaction_Verdict::Failed => {
				State.Failed = State.Failed.saturating_add(1)
			},

			Compaction_Verdict::Compacted => {
				State.Compacted = State.Compacted.saturating_add(1);

				State.Last_No_Progress = None;
			},

			Compaction_Verdict::No_Progress => {
				State.No_Progress = State.No_Progress.saturating_add(1);

				State.Last_No_Progress =
					Some(Outcome.After.unwrap_or(Outcome.Before));
			},

			Compaction_Verdict::Skipped => {
				State.Skipped = State.Skipped.saturating_add(1);
			},
		}

		State.Last = Some(Outcome.clone());
	}

	Hosted::Cache::Metrics::Shared().Compaction(
		Kind,
		Outcome.Before.Reclaimable_Bytes,
		Outcome.Reclaimed_Bytes,
	);
}

/// Aggregate counters and the last outcome per database path.
pub fn Snapshot() -> CompactMetricsRow {
	let Guard =
		Registry().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let mut Out = CompactMetricsRow::default();

	for (_, State) in Guard.iter() {
		Out.Evaluations = Out.Evaluations.saturating_add(State.Evaluations);

		Out.Compacted = Out.Compacted.saturating_add(State.Compacted);

		Out.No_Progress = Out.No_Progress.saturating_add(State.No_Progress);

		Out.Skipped = Out.Skipped.saturating_add(State.Skipped);

		Out.Failed = Out.Failed.saturating_add(State.Failed);

		Out.Reclaimed_Bytes =
			Out.Reclaimed_Bytes.saturating_add(State.Reclaimed_Bytes);

		if let Some(Last) = &State.Last {
			Out.Last.push(Last.clone());
		}
	}

	Out
}

/// The last recorded outcome for one database path.
pub fn Last(Store: &Path) -> Option<Outcome::CompactOutcomeRow> {
	let Guard =
		Registry().lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

	let Key = Store.display().to_string();

	Guard.get(&Key).and_then(|Each| Each.Last.clone())
}

use std::{
	path::Path,
	sync::{Mutex, OnceLock},
};

use bbtree::unsync::BBTreeMap;
use Hosted::Cache::Metrics::Compaction_Verdict;

use super::{Decision::Reason, Outcome, Usage};
