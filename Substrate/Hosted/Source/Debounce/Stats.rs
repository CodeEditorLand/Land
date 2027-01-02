//! # Hosted::Debounce::Stats::Stats: typed cumulative counters and current gauges
//!
//! ## Contract
//!
//! - `Accepted`: new keys admitted into the pending map.
//! - `Coalesced`: submissions that replaced a pending key's value.
//! - `Rejected_Full`: new keys refused because `Capacity` was reached.
//! - `Rejected_Closed`: submissions refused after `Dispose`.
//! - `Ticks`: accepted ticks (matching generation on an open coalescer).
//! - `Stale_Ticks`: ticks rejected for a generation mismatch.
//! - `Idle_Ticks`: accepted ticks that found nothing ready (`Pending`).
//! - `Flushes`: accepted timer ticks that produced at least one ready entry.
//! - `Manual_Flushes`: `Flush` calls that produced at least one entry.
//! - `Flushed_Entries`: entries removed by any timer or manual flush.
//! - `Discarded_Entries`: pending entries cleared by `Dispose`.
//! - `Pending`, `Generation`, `Closed`: current gauges, not cumulative.
//!
//! ## Limits
//!
//! - Counters saturate instead of wrapping; a snapshot is copied, not shared,
//!   and is not a transactional view across owners.

/// Snapshot of one coalescer's cumulative counters and current gauges.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
	/// New keys admitted.
	pub Accepted: u64,

	/// Submissions that replaced a pending key's value.
	pub Coalesced: u64,

	/// New keys refused at capacity.
	pub Rejected_Full: u64,

	/// Submissions refused after dispose.
	pub Rejected_Closed: u64,

	/// Accepted ticks.
	pub Ticks: u64,

	/// Ticks rejected for a generation mismatch.
	pub Stale_Ticks: u64,

	/// Accepted ticks that found nothing ready.
	pub Idle_Ticks: u64,

	/// Timer ticks that produced at least one ready entry.
	pub Flushes: u64,

	/// Manual flushes that produced at least one entry.
	pub Manual_Flushes: u64,

	/// Entries removed by any flush.
	pub Flushed_Entries: u64,

	/// Pending entries discarded by dispose.
	pub Discarded_Entries: u64,

	/// Current pending key count.
	pub Pending: usize,

	/// Current generation.
	pub Generation: u64,

	/// Whether the coalescer has been disposed.
	pub Closed: bool,
}
