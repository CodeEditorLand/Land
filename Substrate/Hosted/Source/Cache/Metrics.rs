//! # Hosted::Cache::Metrics: shared process-local cache decision counters
//!
//! ## Contract
//!
//! - `Counters`: one fixed-size atomic counter set shared by every cache
//!   consumer instead of a private copy per cache: `Hit()`, `Miss()`,
//!   `Repair()`, `Skip()`, `Write()`, `Observe_Corrupt()`,
//!   `Observe_Corrupt_Removed(Count)`, `Observe_Expired(Count)`,
//!   `Refused_Lease()`, `Refused_Lock()`, `Pruned(Evicted, Temps, Objects)` and
//!   `Snapshot()` / `Load()` returning the plain `Snapshot`.
//! - `Snapshot`: `Hits`, `Misses`, `Repairs`, `Skips`, `Pruned`, `Writes`,
//!   `Evicted`, `Expired`, `Corrupt`, `Corrupt_Removed`, `Temps`, `Objects`,
//!   `Leased_Refused` and `Locked_Refused`; `Pruned` is always the sum `Evicted
//!   + Temps + Objects`.
//! - `Snapshot::Line(&self) -> String`: one tab-free `key=value` diagnostic
//!   line.
//! - `Counters::default()` starts every counter at zero; use `Shared_Arc()` for
//!   the one process-wide instance or a fresh instance in isolated tests.
//! - `Compaction_Verdict`: `Skipped`, `Compacted`, `No_Progress` or `Failed`;
//!   `Counters::Compaction(Verdict, Reclaimable_Bytes, Reclaimed_Bytes)`
//!   records one redb compaction scheduler decision and its measured bytes,
//!   exposed as `Compaction_Evaluations`, `Compactions`,
//!   `Compaction_No_Progress`, `Compaction_Skipped`, `Compaction_Failed`,
//!   `Compaction_Reclaimed_Bytes`, `Compaction_Last_Reclaimable_Bytes` and
//!   `Compaction_Last_Reclaimed_Bytes`.
//! - `Shared() -> &'static Counters` / `Shared_Arc() -> Arc<Counters>`: the one
//!   process-global counters instance every cache consumer, the Store
//!   compaction scheduler and the fact-cache shard owners record into, so
//!   `Performance::Metrics` observes one aggregate snapshot; tests may pass a
//!   fresh `Counters` instance explicitly for isolation.
//! - Fact-cache shard/migration metrics: `Counters::{Garbage, Migration,
//!   Migration_Repair, Isolated}` add aggregate `Garbage_Removed`,
//!   `Garbage_Errors`, `Migration_Migrated`, `Migration_Kept`,
//!   `Migration_Undecodable`, `Migration_Rolled_Back`,
//!   `Migration_Index_Repaired`, `Migration_Index_Removed`,
//!   `Migration_Manifest_Repaired` and `Corruption_Isolated`; `Shard(Label)`
//!   returns the per-shard counter set keyed by the shard label and `Shards()
//!   -> Vec<Shard_Snapshot>` snapshots every shard in label order.
//! - `Shard_Counters`: per-shard compaction (compacted/skipped/no-progress/
//!   failed/reclaimed), garbage-collection removed/errors and migration/repair/
//!   rollback/isolation counters; `Shard_Snapshot` is its plain-data view with
//!   `Line()`.
//!
//! ## Limits
//!
//! - Process-local only; counters are not persisted or shared across processes.
//! - Relaxed atomics: snapshots are approximate under concurrent updates.

use std::sync::{
	Arc,
	Mutex,
	OnceLock,
	atomic::{AtomicU64, Ordering},
};

use bbtree::unsync::BBTreeMap;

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
	Hits: AtomicU64,

	Misses: AtomicU64,

	Repairs: AtomicU64,

	Skips: AtomicU64,

	Writes: AtomicU64,

	Evicted: AtomicU64,

	Expired: AtomicU64,

	Corrupt: AtomicU64,

	Corrupt_Removed: AtomicU64,

	Temps: AtomicU64,

	Objects: AtomicU64,

	Leased_Refused: AtomicU64,

	Locked_Refused: AtomicU64,

	Compaction_Evaluations: AtomicU64,

	Compactions: AtomicU64,

	Compaction_No_Progress: AtomicU64,

	Compaction_Skipped: AtomicU64,

	Compaction_Failed: AtomicU64,

	Compaction_Reclaimed_Bytes: AtomicU64,

	Compaction_Last_Reclaimable_Bytes: AtomicU64,

	Compaction_Last_Reclaimed_Bytes: AtomicU64,

	Garbage_Removed: AtomicU64,

	Garbage_Errors: AtomicU64,

	Migration_Migrated: AtomicU64,

	Migration_Kept: AtomicU64,

	Migration_Undecodable: AtomicU64,

	Migration_Rolled_Back: AtomicU64,

	Migration_Index_Repaired: AtomicU64,

	Migration_Index_Removed: AtomicU64,

	Migration_Manifest_Repaired: AtomicU64,

	Corruption_Isolated: AtomicU64,
}

/// Plain-data view of one counter set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	/// Decisions served from a verified cache record without running the body.
	pub Hits: u64,

	/// Decisions that ran the body because no verified record matched.
	pub Misses: u64,

	/// Decisions that repaired a missing or altered output from a verified
	/// object.
	pub Repairs: u64,

	/// Decisions that ran the body without caching because inputs were
	/// volatile or unfingerprintable.
	pub Skips: u64,

	/// Records written to the shared manager.
	pub Writes: u64,

	/// Records evicted by collection or dead-row eviction.
	pub Evicted: u64,

	/// Records expired by age or a closed session.
	pub Expired: u64,

	/// Corrupt entries observed on read.
	pub Corrupt: u64,

	/// Corrupt entries removed by collection.
	pub Corrupt_Removed: u64,

	/// Stale temp files removed by collection or sweep.
	pub Temps: u64,

	/// Unreferenced content objects removed by collection or sweep.
	pub Objects: u64,

	/// Mutations refused because an active lease holds the slot.
	pub Leased_Refused: u64,

	/// Mutations refused because the cache lock was contended.
	pub Locked_Refused: u64,

	/// Records, temp files and objects removed in total.
	pub Pruned: u64,

	/// Total redb compaction scheduler evaluations recorded.
	pub Compaction_Evaluations: u64,

	/// Evaluations where compaction made progress.
	pub Compactions: u64,

	/// Evaluations where redb made no progress and the file did not shrink.
	pub Compaction_No_Progress: u64,

	/// Evaluations skipped by thresholds, no-op suppression or absence.
	pub Compaction_Skipped: u64,

	/// Evaluations that failed to open or compact.
	pub Compaction_Failed: u64,

	/// Total measured file bytes reclaimed by compaction.
	pub Compaction_Reclaimed_Bytes: u64,

	/// Last measured reclaimable bytes before a compaction decision.
	pub Compaction_Last_Reclaimable_Bytes: u64,

	/// Last measured reclaimed bytes after a compaction decision.
	pub Compaction_Last_Reclaimed_Bytes: u64,

	/// Records removed by sharded fact-cache garbage collection.
	pub Garbage_Removed: u64,

	/// Shard garbage-collection errors isolated from the other shards.
	pub Garbage_Errors: u64,

	/// Legacy rows migrated into shard databases.
	pub Migration_Migrated: u64,

	/// Legacy rows already present identically in their shard (idempotent
	/// keep).
	pub Migration_Kept: u64,

	/// Undecodable/foreign legacy rows kept in the Other shard.
	pub Migration_Undecodable: u64,

	/// Newly created shard databases removed by migration rollback.
	pub Migration_Rolled_Back: u64,

	/// Valid legacy index records rewritten into their shards.
	pub Migration_Index_Repaired: u64,

	/// Corrupt current-version index records removed from their shards.
	pub Migration_Index_Removed: u64,

	/// Manifest records rebuilt from valid shard index records.
	pub Migration_Manifest_Repaired: u64,

	/// Shard errors isolated while other shards continued.
	pub Corruption_Isolated: u64,
}

impl Counters {
	/// Record one verified hit.
	pub fn Hit(&self) { self.Hits.fetch_add(1, Ordering::Relaxed); }

	/// Record one miss.
	pub fn Miss(&self) { self.Misses.fetch_add(1, Ordering::Relaxed); }

	/// Record one repair.
	pub fn Repair(&self) { self.Repairs.fetch_add(1, Ordering::Relaxed); }

	/// Record one corrupt cache entry, object or archive observed by a
	/// consumer.
	pub fn Observe_Corrupt(&self) {
		self.Corrupt.fetch_add(1, Ordering::Relaxed);
	}

	/// Record corrupt entries removed by collection or GC.
	pub fn Observe_Corrupt_Removed(&self, Count: u64) {
		self.Corrupt_Removed.fetch_add(Count, Ordering::Relaxed);
	}

	/// Record entries expired by age or closed-session collection.
	pub fn Observe_Expired(&self, Count: u64) {
		self.Expired.fetch_add(Count, Ordering::Relaxed);
	}

	/// Record one mutation refused because an active lease holds the slot.
	pub fn Refused_Lease(&self) {
		self.Leased_Refused.fetch_add(1, Ordering::Relaxed);
	}

	/// Record one mutation refused because the cache lock was contended.
	pub fn Refused_Lock(&self) {
		self.Locked_Refused.fetch_add(1, Ordering::Relaxed);
	}

	/// Record one uncacheable skip.
	pub fn Skip(&self) { self.Skips.fetch_add(1, Ordering::Relaxed); }

	/// Record one written record.
	pub fn Write(&self) { self.Writes.fetch_add(1, Ordering::Relaxed); }

	/// Add removed records, temp files and objects.
	pub fn Pruned(&self, Evicted: u64, Temps: u64, Objects: u64) {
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
			Hits: self.Hits.load(Ordering::Relaxed),

			Misses: self.Misses.load(Ordering::Relaxed),

			Repairs: self.Repairs.load(Ordering::Relaxed),

			Skips: self.Skips.load(Ordering::Relaxed),

			Writes: self.Writes.load(Ordering::Relaxed),

			Evicted,

			Expired: self.Expired.load(Ordering::Relaxed),

			Corrupt: self.Corrupt.load(Ordering::Relaxed),

			Corrupt_Removed: self.Corrupt_Removed.load(Ordering::Relaxed),

			Temps,

			Objects,

			Leased_Refused: self.Leased_Refused.load(Ordering::Relaxed),

			Locked_Refused: self.Locked_Refused.load(Ordering::Relaxed),

			Pruned: Evicted.saturating_add(Temps).saturating_add(Objects),

			Compaction_Evaluations: self
				.Compaction_Evaluations
				.load(Ordering::Relaxed),

			Compactions: self.Compactions.load(Ordering::Relaxed),

			Compaction_No_Progress: self
				.Compaction_No_Progress
				.load(Ordering::Relaxed),

			Compaction_Skipped: self.Compaction_Skipped.load(Ordering::Relaxed),

			Compaction_Failed: self.Compaction_Failed.load(Ordering::Relaxed),

			Compaction_Reclaimed_Bytes: self
				.Compaction_Reclaimed_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimable_Bytes: self
				.Compaction_Last_Reclaimable_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimed_Bytes: self
				.Compaction_Last_Reclaimed_Bytes
				.load(Ordering::Relaxed),

			Garbage_Removed: self.Garbage_Removed.load(Ordering::Relaxed),

			Garbage_Errors: self.Garbage_Errors.load(Ordering::Relaxed),

			Migration_Migrated: self.Migration_Migrated.load(Ordering::Relaxed),

			Migration_Kept: self.Migration_Kept.load(Ordering::Relaxed),

			Migration_Undecodable: self
				.Migration_Undecodable
				.load(Ordering::Relaxed),

			Migration_Rolled_Back: self
				.Migration_Rolled_Back
				.load(Ordering::Relaxed),

			Migration_Index_Repaired: self
				.Migration_Index_Repaired
				.load(Ordering::Relaxed),

			Migration_Index_Removed: self
				.Migration_Index_Removed
				.load(Ordering::Relaxed),

			Migration_Manifest_Repaired: self
				.Migration_Manifest_Repaired
				.load(Ordering::Relaxed),

			Corruption_Isolated: self
				.Corruption_Isolated
				.load(Ordering::Relaxed),
		}
	}

	/// Alias of `Snapshot` matching the manager stats spelling.
	pub fn Load(&self) -> Snapshot { self.Snapshot() }

	/// Record one redb compaction scheduler decision and its measured bytes.
	pub fn Compaction(
		&self,

		Verdict: Compaction_Verdict,

		Reclaimable_Bytes: u64,

		Reclaimed_Bytes: u64,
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

	/// Record one sharded garbage-collection pass (removed records and errors).
	pub fn Garbage(&self, Removed: u64, Errors: u64) {
		self.Garbage_Removed.fetch_add(Removed, Ordering::Relaxed);

		self.Garbage_Errors.fetch_add(Errors, Ordering::Relaxed);
	}

	/// Record one legacy-cache migration pass and its rollback count.
	pub fn Migration(
		&self,

		Migrated: u64,

		Kept: u64,

		Undecodable: u64,

		Rolled_Back: u64,
	) {
		self.Migration_Migrated.fetch_add(Migrated, Ordering::Relaxed);

		self.Migration_Kept.fetch_add(Kept, Ordering::Relaxed);

		self.Migration_Undecodable.fetch_add(Undecodable, Ordering::Relaxed);

		self.Migration_Rolled_Back.fetch_add(Rolled_Back, Ordering::Relaxed);
	}

	/// Record one migration verification/repair pass.
	pub fn Migration_Repair(
		&self,

		Index_Repaired: u64,

		Index_Removed: u64,

		Manifest_Repaired: u64,
	) {
		self.Migration_Index_Repaired
			.fetch_add(Index_Repaired, Ordering::Relaxed);

		self.Migration_Index_Removed
			.fetch_add(Index_Removed, Ordering::Relaxed);

		self.Migration_Manifest_Repaired
			.fetch_add(Manifest_Repaired, Ordering::Relaxed);
	}

	/// Record one or more shard errors isolated while other shards continued.
	pub fn Isolated(&self, Count: u64) {
		self.Corruption_Isolated.fetch_add(Count, Ordering::Relaxed);
	}
}

/// The one process-global counters instance shared by cache consumers and the
/// compaction/fact-cache shard owners.
fn Shared_Instance() -> &'static Arc<Counters> {
	static Instance: OnceLock<Arc<Counters>> = OnceLock::new();

	Instance.get_or_init(|| Arc::new(Counters::default()))
}

/// Borrow the one process-global counters instance.
pub fn Shared() -> &'static Counters { &**Shared_Instance() }

/// Clone the one process-global counters handle for consumers that store an
/// `Arc<Counters>` in their context.
pub fn Shared_Arc() -> Arc<Counters> { Shared_Instance().clone() }

/// Per-shard fact-cache compaction, garbage-collection and migration counters.
#[derive(Default)]
pub struct Shard_Counters {
	Compaction_Evaluations: AtomicU64,

	Compactions: AtomicU64,

	Compaction_No_Progress: AtomicU64,

	Compaction_Skipped: AtomicU64,

	Compaction_Failed: AtomicU64,

	Compaction_Reclaimed_Bytes: AtomicU64,

	Compaction_Last_Reclaimable_Bytes: AtomicU64,

	Compaction_Last_Reclaimed_Bytes: AtomicU64,

	Garbage_Removed: AtomicU64,

	Garbage_Errors: AtomicU64,

	Migration_Migrated: AtomicU64,

	Migration_Kept: AtomicU64,

	Migration_Undecodable: AtomicU64,

	Migration_Rolled_Back: AtomicU64,

	Migration_Index_Repaired: AtomicU64,

	Migration_Index_Removed: AtomicU64,

	Migration_Manifest_Repaired: AtomicU64,

	Corruption_Isolated: AtomicU64,
}

/// Plain-data view of one shard's counters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shard_Snapshot {
	/// Shard label (`fact-cache/<shard>`).
	pub Label: String,

	pub Compaction_Evaluations: u64,

	pub Compactions: u64,

	pub Compaction_No_Progress: u64,

	pub Compaction_Skipped: u64,

	pub Compaction_Failed: u64,

	pub Compaction_Reclaimed_Bytes: u64,

	pub Compaction_Last_Reclaimable_Bytes: u64,

	pub Compaction_Last_Reclaimed_Bytes: u64,

	pub Garbage_Removed: u64,

	pub Garbage_Errors: u64,

	pub Migration_Migrated: u64,

	pub Migration_Kept: u64,

	pub Migration_Undecodable: u64,

	pub Migration_Rolled_Back: u64,

	pub Migration_Index_Repaired: u64,

	pub Migration_Index_Removed: u64,

	pub Migration_Manifest_Repaired: u64,

	pub Corruption_Isolated: u64,
}

impl Shard_Counters {
	/// Record one compaction scheduler verdict for this shard.
	pub fn Compaction(
		&self,

		Verdict: Compaction_Verdict,

		Reclaimable_Bytes: u64,

		Reclaimed_Bytes: u64,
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

	/// Record one garbage-collection pass for this shard.
	pub fn Garbage(&self, Removed: u64, Errors: u64) {
		self.Garbage_Removed.fetch_add(Removed, Ordering::Relaxed);

		self.Garbage_Errors.fetch_add(Errors, Ordering::Relaxed);
	}

	/// Record one legacy-cache migration pass for this shard.
	pub fn Migration(
		&self,

		Migrated: u64,

		Kept: u64,

		Undecodable: u64,

		Rolled_Back: u64,
	) {
		self.Migration_Migrated.fetch_add(Migrated, Ordering::Relaxed);

		self.Migration_Kept.fetch_add(Kept, Ordering::Relaxed);

		self.Migration_Undecodable.fetch_add(Undecodable, Ordering::Relaxed);

		self.Migration_Rolled_Back.fetch_add(Rolled_Back, Ordering::Relaxed);
	}

	/// Record one verification/repair pass for this shard.
	pub fn Migration_Repair(
		&self,

		Index_Repaired: u64,

		Index_Removed: u64,

		Manifest_Repaired: u64,
	) {
		self.Migration_Index_Repaired
			.fetch_add(Index_Repaired, Ordering::Relaxed);

		self.Migration_Index_Removed
			.fetch_add(Index_Removed, Ordering::Relaxed);

		self.Migration_Manifest_Repaired
			.fetch_add(Manifest_Repaired, Ordering::Relaxed);
	}

	/// Record one or more shard errors isolated while other shards continued.
	pub fn Isolated(&self, Count: u64) {
		self.Corruption_Isolated.fetch_add(Count, Ordering::Relaxed);
	}

	/// Snapshot this shard's counters under `Label`.
	pub fn Snapshot(&self, Label: &str) -> Shard_Snapshot {
		Shard_Snapshot {
			Label: Label.to_string(),

			Compaction_Evaluations: self
				.Compaction_Evaluations
				.load(Ordering::Relaxed),

			Compactions: self.Compactions.load(Ordering::Relaxed),

			Compaction_No_Progress: self
				.Compaction_No_Progress
				.load(Ordering::Relaxed),

			Compaction_Skipped: self.Compaction_Skipped.load(Ordering::Relaxed),

			Compaction_Failed: self.Compaction_Failed.load(Ordering::Relaxed),

			Compaction_Reclaimed_Bytes: self
				.Compaction_Reclaimed_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimable_Bytes: self
				.Compaction_Last_Reclaimable_Bytes
				.load(Ordering::Relaxed),

			Compaction_Last_Reclaimed_Bytes: self
				.Compaction_Last_Reclaimed_Bytes
				.load(Ordering::Relaxed),

			Garbage_Removed: self.Garbage_Removed.load(Ordering::Relaxed),

			Garbage_Errors: self.Garbage_Errors.load(Ordering::Relaxed),

			Migration_Migrated: self.Migration_Migrated.load(Ordering::Relaxed),

			Migration_Kept: self.Migration_Kept.load(Ordering::Relaxed),

			Migration_Undecodable: self
				.Migration_Undecodable
				.load(Ordering::Relaxed),

			Migration_Rolled_Back: self
				.Migration_Rolled_Back
				.load(Ordering::Relaxed),

			Migration_Index_Repaired: self
				.Migration_Index_Repaired
				.load(Ordering::Relaxed),

			Migration_Index_Removed: self
				.Migration_Index_Removed
				.load(Ordering::Relaxed),

			Migration_Manifest_Repaired: self
				.Migration_Manifest_Repaired
				.load(Ordering::Relaxed),

			Corruption_Isolated: self
				.Corruption_Isolated
				.load(Ordering::Relaxed),
		}
	}
}

impl Shard_Snapshot {
	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"shard={} compaction_evaluations={} compaction_compacted={} compaction_no_progress={} compaction_skipped={} compaction_failed={} compaction_reclaimed_bytes={} garbage_removed={} garbage_errors={} migration_migrated={} migration_kept={} migration_undecodable={} migration_rolled_back={} migration_index_repaired={} migration_index_removed={} migration_manifest_repaired={} corruption_isolated={}",
			self.Label.replace('\t', " "),
			self.Compaction_Evaluations,
			self.Compactions,
			self.Compaction_No_Progress,
			self.Compaction_Skipped,
			self.Compaction_Failed,
			self.Compaction_Reclaimed_Bytes,
			self.Garbage_Removed,
			self.Garbage_Errors,
			self.Migration_Migrated,
			self.Migration_Kept,
			self.Migration_Undecodable,
			self.Migration_Rolled_Back,
			self.Migration_Index_Repaired,
			self.Migration_Index_Removed,
			self.Migration_Manifest_Repaired,
			self.Corruption_Isolated,
		)
	}
}

fn Shard_Registry() -> &'static Mutex<BBTreeMap<String, Arc<Shard_Counters>>> {
	static Registry: OnceLock<Mutex<BBTreeMap<String, Arc<Shard_Counters>>>> =
		OnceLock::new();

	Registry.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// The per-shard counter set for `Label`, created on first use.
pub fn Shard(Label: &str) -> Arc<Shard_Counters> {
	let mut Guard = Shard_Registry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	if let Some(Each) = Guard.get(Label) {
		return Each.clone();
	}

	let Counters = Arc::new(Shard_Counters::default());

	Guard.insert(Label.to_string(), Counters.clone());

	Counters
}

/// Every shard counter snapshot in label order.
pub fn Shards() -> Vec<Shard_Snapshot> {
	let Guard = Shard_Registry()
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner());

	Guard.iter().map(|(Label, Counters)| Counters.Snapshot(Label)).collect()
}

impl Snapshot {
	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"hits={} misses={} repairs={} skips={} writes={} evicted={} expired={} corrupt={} corrupt_removed={} temps={} objects={} leased_refused={} locked_refused={} pruned={} compaction_evaluations={} compaction_compacted={} compaction_no_progress={} compaction_skipped={} compaction_failed={} compaction_reclaimed_bytes={} compaction_reclaimable_bytes={} compaction_reclaimed_last={} garbage_removed={} garbage_errors={} migration_migrated={} migration_kept={} migration_undecodable={} migration_rolled_back={} migration_index_repaired={} migration_index_removed={} migration_manifest_repaired={} corruption_isolated={}",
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
			self.Garbage_Removed,
			self.Garbage_Errors,
			self.Migration_Migrated,
			self.Migration_Kept,
			self.Migration_Undecodable,
			self.Migration_Rolled_Back,
			self.Migration_Index_Repaired,
			self.Migration_Index_Removed,
			self.Migration_Manifest_Repaired,
			self.Corruption_Isolated,
		)
	}
}
