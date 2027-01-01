//! # Hosted::Cache::Stats: typed counters for the shared cache manager
//!
//! ## Contract
//!
//! - `Counters`: process-local atomic decision counters (`Hits`, `Misses`,
//!   `Stale`, `Corrupt`, `Writes`, `Evicted`, `Expired`, `Cleared`,
//!   `Corrupt_Removed`, `Temps_Removed`, `Leased_Refused`, `Locked_Refused`).
//! - `Snapshot`: plain-data view combining those counters with on-disk
//!   `Entries`, `Bytes` and `Leases` counts.
//! - `Line`: one tab-free `key=value` diagnostic line.
//!
//! ## Limits
//!
//! - Counters are per manager instance (shared by clones), not cross-process.
//! - `Entries`, `Bytes` and `Leases` are scanned from disk on `Snapshot`.

use std::sync::atomic::{AtomicU64, Ordering};

/// Atomic decision counters owned by one cache manager instance.
#[derive(Default)]
pub struct Counters {
	pub Hits: AtomicU64,

	pub Misses: AtomicU64,

	pub Stale: AtomicU64,

	pub Corrupt: AtomicU64,

	pub Writes: AtomicU64,

	pub Evicted: AtomicU64,

	pub Expired: AtomicU64,

	pub Cleared: AtomicU64,

	pub Corrupt_Removed: AtomicU64,

	pub Temps_Removed: AtomicU64,

	pub Leased_Refused: AtomicU64,

	pub Locked_Refused: AtomicU64,
}

/// Plain-data cache statistics snapshot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
	pub Hits: u64,

	pub Misses: u64,

	pub Stale: u64,

	pub Corrupt: u64,

	pub Writes: u64,

	pub Evicted: u64,

	pub Expired: u64,

	pub Cleared: u64,

	pub Corrupt_Removed: u64,

	pub Temps_Removed: u64,

	pub Leased_Refused: u64,

	pub Locked_Refused: u64,

	pub Entries: u64,

	pub Bytes: u64,

	pub Leases: u64,
}

impl Counters {
	/// Snapshot the decision counters without touching the filesystem.
	pub fn Load(&self) -> Snapshot {
		Snapshot {
			Hits: self.Hits.load(Ordering::Relaxed),

			Misses: self.Misses.load(Ordering::Relaxed),

			Stale: self.Stale.load(Ordering::Relaxed),

			Corrupt: self.Corrupt.load(Ordering::Relaxed),

			Writes: self.Writes.load(Ordering::Relaxed),

			Evicted: self.Evicted.load(Ordering::Relaxed),

			Expired: self.Expired.load(Ordering::Relaxed),

			Cleared: self.Cleared.load(Ordering::Relaxed),

			Corrupt_Removed: self.Corrupt_Removed.load(Ordering::Relaxed),

			Temps_Removed: self.Temps_Removed.load(Ordering::Relaxed),

			Leased_Refused: self.Leased_Refused.load(Ordering::Relaxed),

			Locked_Refused: self.Locked_Refused.load(Ordering::Relaxed),

			Entries: 0,

			Bytes: 0,

			Leases: 0,
		}
	}

	/// Increment one counter by one.
	pub fn Bump(Counter: &AtomicU64) {
		Counter.fetch_add(1, Ordering::Relaxed);
	}

	/// Add `Value` to one counter.
	pub fn Add(Counter: &AtomicU64, Value: u64) {
		Counter.fetch_add(Value, Ordering::Relaxed);
	}
}

impl Snapshot {
	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"hits={} misses={} stale={} corrupt={} writes={} evicted={} expired={} cleared={} corrupt_removed={} temps_removed={} leased_refused={} locked_refused={} entries={} bytes={} leases={}",
			self.Hits,
			self.Misses,
			self.Stale,
			self.Corrupt,
			self.Writes,
			self.Evicted,
			self.Expired,
			self.Cleared,
			self.Corrupt_Removed,
			self.Temps_Removed,
			self.Leased_Refused,
			self.Locked_Refused,
			self.Entries,
			self.Bytes,
			self.Leases,
		)
	}
}
