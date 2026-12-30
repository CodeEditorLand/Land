//! # Hosted::Cache::Metrics: shared process-local cache decision counters
//!
//! ## Contract
//!
//! - `Counters`: one fixed-size atomic counter set shared by every cache
//!   consumer instead of a private copy per cache: `Hit()`, `Miss()`,
//!   `Repair()`, `Skip()`, `Write()`, `Pruned(Evicted, Temps, Objects)` and
//!   `Snapshot()` / `Load()` returning the plain `Snapshot`.
//! - `Snapshot`: `Hits`, `Misses`, `Repairs`, `Skips`, `Pruned`, `Writes`,
//!   `Evicted`, `Expired`, `Corrupt`, `Corrupt_Removed`, `Temps`, `Objects`,
//!   `Leased_Refused` and `Locked_Refused`; `Pruned` is always the sum `Evicted
//!   + Temps + Objects`.
//! - `Snapshot::Line(&self) -> String`: one tab-free `key=value` diagnostic
//!   line.
//! - `Counters::default()` starts every counter at zero; clones share nothing
//!   (consumers wrap them in `Arc` for process-wide sharing).
//! - `Compaction_Verdict`: `Skipped`, `Compacted`, `No_Progress` or `Failed`;
//!   `Counters::Compaction(Verdict, Reclaimable_Bytes, Reclaimed_Bytes)`
//!   records one redb compaction scheduler decision and its measured bytes,
//!   exposed as `Compaction_Evaluations`, `Compactions`,
//!   `Compaction_No_Progress`, `Compaction_Skipped`, `Compaction_Failed`,
//!   `Compaction_Reclaimed_Bytes`, `Compaction_Last_Reclaimable_Bytes` and
//!   `Compaction_Last_Reclaimed_Bytes`.
//! - `Shared() -> &'static Counters`: the one process-global counters instance
//!   the Store compaction scheduler records into.
//!
//! ## Limits
//!
//! - Process-local only; counters are not persisted or shared across processes.
//! - Relaxed atomics: snapshots are approximate under concurrent updates.

use std::sync::{
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

/// Verdict of one redb compaction scheduler decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compaction_Verdict {
	/// Compaction was skipped by thresholds, no-op suppression or absence.
	Skipped,

	/// Compaction made progress (redb moved pages or the file shrank).
	Compacted,

	/// redb made no progress and the file did not shrink.
	No_Progress,

	/// Opening or compacting the database failed.
	Failed,
}

/// Atomic decision counters shared by cache consumers.
#[derive(Default)]
pub struct Counters {
	Hits:AtomicU64,

	Misses:AtomicU64,

	Repairs:AtomicU64,

	Skips:AtomicU64,

	Writes:AtomicU64,

	Evicted:AtomicU64,

	Expired:AtomicU64,

	Corrupt:AtomicU64,

	Corrupt_Removed:AtomicU64,

	Temps:AtomicU64,

	Objects:AtomicU64,

	Leased_Refused:AtomicU64,

	Locked_Refused:AtomicU64,

	Compaction_Evaluations:AtomicU64,

	Compactions:AtomicU64,

	Compaction_No_Progress:AtomicU64,

	Compaction_Skipped:AtomicU64,

	Compaction_Failed:AtomicU64,

	Compaction_Reclaimed_Bytes:AtomicU64,

	Compaction_Last_Reclaimable_Bytes:AtomicU64,

	Compaction_Last_Reclaimed_Bytes:AtomicU64,
}

/// Plain-data view of one counter set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	/// Decisions served from a verified cache record without running the body.
	pub Hits:u64,

	/// Decisions that ran the body because no verified record matched.
	pub Misses:u64,

	/// Decisions that repaired a missing or altered output from a verified
	/// object.
	pub Repairs:u64,

	/// Decisions that ran the body without caching because inputs were
	/// volatile or unfingerprintable.
	pub Skips:u64,

	/// Records written to the shared manager.
	pub Writes:u64,

	/// Records evicted by collection or dead-row eviction.
	pub Evicted:u64,

	/// Records expired by age or a closed session.
	pub Expired:u64,

	/// Corrupt entries observed on read.
	pub Corrupt:u64,

	/// Corrupt entries removed by collection.
	pub Corrupt_Removed:u64,

	/// Stale temp files removed by collection or sweep.
	pub Temps:u64,

	/// Unreferenced content objects removed by collection or sweep.
	pub Objects:u64,

	/// Mutations refused because an active lease holds the slot.
	pub Leased_Refused:u64,

	/// Mutations refused because the cache lock was contended.
	pub Locked_Refused:u64,

	/// Records, temp files and objects removed in total.
	pub Pruned:u64,

	/// Total redb compaction scheduler evaluations recorded.
	pub Compaction_Evaluations:u64,

	/// Evaluations where compaction made progress.
	pub Compactions:u64,

	/// Evaluations where redb made no progress and the file did not shrink.
	pub Compaction_No_Progress:u64,

	/// Evaluations skipped by thresholds, no-op suppression or absence.
	pub Compaction_Skipped:u64,

	/// Evaluations that failed to open or compact.
	pub Compaction_Failed:u64,

	/// Total measured file bytes reclaimed by compaction.
	pub Compaction_Reclaimed_Bytes:u64,

	/// Last measured reclaimable bytes before a compaction decision.
	pub Compaction_Last_Reclaimable_Bytes:u64,

	/// Last measured reclaimed bytes after a compaction decision.
	pub Compaction_Last_Reclaimed_Bytes:u64,
}

impl Counters {
	/// Record one verified hit.
	pub fn Hit(&self) { self.Hits.fetch_add(1, Ordering::Relaxed); }

	/// Record one miss.
	pub fn Miss(&self) { self.Misses.fetch_add(1, Ordering::Relaxed); }

	/// Record one repair.
	pub fn Repair(&self) { self.Repairs.fetch_add(1, Ordering::Relaxed); }

	/// Record one uncacheable skip.
	pub fn Skip(&self) { self.Skips.fetch_add(1, Ordering::Relaxed); }

	/// Record one written record.
	pub fn Write(&self) { self.Writes.fetch_add(1, Ordering::Relaxed); }

	/// Add removed records, temp files and objects.
	pub fn Pruned(&self, Evicted:u64, Temps:u64, Objects:u64) {
		self.Evicted.fetch_add(Evicted, Ordering::Relaxed);

		self.Temps.fetch_add(Temps, Ordering::Relaxed);

		self.Objects.fetch_add(Objects, Ordering::Relaxed);
	}

	/// Copy every counter without blocking other callers.
	pub fn Snapshot(&self) -> Snapshot {
		let Evicted = self.Evicted.load(Ordering::Relaxed);

		let Temps = self.Temps.load(Ordering::Relaxed);

		let Objects = self.Objects.load(Ordering::Relaxed);

		Snapshot {
			Hits:self.Hits.load(Ordering::Relaxed),

			Misses:self.Misses.load(Ordering::Relaxed),

			Repairs:self.Repairs.load(Ordering::Relaxed),

			Skips:self.Skips.load(Ordering::Relaxed),

			Writes:self.Writes.load(Ordering::Relaxed),

			Evicted,

			Expired:self.Expired.load(Ordering::Relaxed),

			Corrupt:self.Corrupt.load(Ordering::Relaxed),

			Corrupt_Removed:self.Corrupt_Removed.load(Ordering::Relaxed),

			Temps,

			Objects,

			Leased_Refused:self.Leased_Refused.load(Ordering::Relaxed),

			Locked_Refused:self.Locked_Refused.load(Ordering::Relaxed),

			Pruned:Evicted.saturating_add(Temps).saturating_add(Objects),

			Compaction_Evaluations:self
				.Compaction_Evaluations
				.load(Ordering::Relaxed),

			Compactions:self.Compactions.load(Ordering::Relaxed),

			Compaction_No_Progress:self
				.Compaction_No_Progress
				.load(Ordering::Relaxed),

			Compaction_Skipped:self.Compaction_Skipped.load(Ordering::Relaxed),

			Compaction_Failed:self.Compaction_Failed.load(Ordering::Relaxed),

			Compaction_Reclaimed_Bytes:self
				.Compaction_Reclaimed_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimable_Bytes:self
				.Compaction_Last_Reclaimable_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimed_Bytes:self
				.Compaction_Last_Reclaimed_Bytes
				.load(Ordering::Relaxed),
		}
	}

	/// Alias of `Snapshot` matching the manager stats spelling.
	pub fn Load(&self) -> Snapshot { self.Snapshot() }

	/// Record one redb compaction scheduler decision and its measured bytes.
	pub fn Compaction(
		&self,

		Verdict:Compaction_Verdict,

		Reclaimable_Bytes:u64,

		Reclaimed_Bytes:u64,
	) {
		self.Compaction_Evaluations.fetch_add(1, Ordering::Relaxed);

		match Verdict {
			Compaction_Verdict::Skipped => {
				self.Compaction_Skipped.fetch_add(1, Ordering::Relaxed)
			},

			Compaction_Verdict::Compacted => {
				self.Compactions.fetch_add(1, Ordering::Relaxed)
			},

			Compaction_Verdict::No_Progress => {
				self.Compaction_No_Progress.fetch_add(1, Ordering::Relaxed)
			},

			Compaction_Verdict::Failed => {
				self.Compaction_Failed.fetch_add(1, Ordering::Relaxed)
			},
		};

		self.Compaction_Reclaimed_Bytes
			.fetch_add(Reclaimed_Bytes, Ordering::Relaxed);

		self.Compaction_Last_Reclaimable_Bytes
			.store(Reclaimable_Bytes, Ordering::Relaxed);

		self.Compaction_Last_Reclaimed_Bytes
			.store(Reclaimed_Bytes, Ordering::Relaxed);
	}
}

/// The one process-global counters instance the compaction scheduler records
/// into.
pub fn Shared() -> &'static Counters {
	static Instance:OnceLock<Counters> = OnceLock::new();

	Instance.get_or_init(Counters::default)
}

impl Snapshot {
	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"hits={} misses={} repairs={} skips={} writes={} evicted={} expired={} corrupt={} corrupt_removed={} temps={} objects={} leased_refused={} locked_refused={} pruned={} compaction_evaluations={} compaction_compacted={} compaction_no_progress={} compaction_skipped={} compaction_failed={} compaction_reclaimed_bytes={} compaction_reclaimable_bytes={} compaction_reclaimed_last={}",
			self.Hits,
			self.Misses,
			self.Repairs,
			self.Skips,
			self.Writes,
			self.Evicted,
			self.Expired,
			self.Corrupt,
			self.Corrupt_Removed,
			self.Temps,
			self.Objects,
			self.Leased_Refused,
			self.Locked_Refused,
			self.Pruned,
			self.Compaction_Evaluations,
			self.Compactions,
			self.Compaction_No_Progress,
			self.Compaction_Skipped,
			self.Compaction_Failed,
			self.Compaction_Reclaimed_Bytes,
			self.Compaction_Last_Reclaimable_Bytes,
			self.Compaction_Last_Reclaimed_Bytes,
		)
	}
}
