//! # Reactor::Operation::Metrics: atomic counters of one operation runtime
//!
//! ## Contract
//!
//! - Each counter MUST be a relaxed atomic integer incremented or decremented
//!   exactly once per lifecycle event.
//! - `snapshot` MUST copy every counter into a `MetricsSnapshot`.
//!
//! ## Limits
//!
//! - Shared through `Operations`; the counters are bounded (a fixed set of
//!   integers) and never accumulate per-key state.

use std::sync::atomic::{AtomicU64, Ordering};

use super::MetricsSnapshot;

/// Atomic operation-runtime counters shared by every `Operations` clone.
#[derive(Debug, Default)]
pub struct Metrics {
	/// Operations admitted.
	pub(super) submitted: AtomicU64,

	/// Operations currently in flight.
	pub(super) active: AtomicU64,

	/// Completed outcomes.
	pub(super) completed: AtomicU64,

	/// Failed outcomes.
	pub(super) failed: AtomicU64,

	/// Degraded outcomes.
	pub(super) degraded: AtomicU64,

	/// Timed-out outcomes.
	pub(super) timed_out: AtomicU64,

	/// Cancelled outcomes.
	pub(super) cancelled: AtomicU64,

	/// Overload refusals.
	pub(super) rejected: AtomicU64,

	/// Stale late results.
	pub(super) stale_completions: AtomicU64,

	/// Retries scheduled.
	pub(super) retries: AtomicU64,
}

impl Metrics {
	/// Build zeroed counters.
	pub fn new() -> Self { Self::default() }

	/// Copy every counter into a snapshot.
	pub fn snapshot(&self) -> MetricsSnapshot {
		MetricsSnapshot {
			submitted: Carrier::ContainerCount::New(
				self.submitted.load(Ordering::Relaxed),
			),

			active: Carrier::ContainerCount::New(
				self.active.load(Ordering::Relaxed),
			),

			completed: Carrier::ContainerCount::New(
				self.completed.load(Ordering::Relaxed),
			),

			failed: Carrier::ContainerCount::New(
				self.failed.load(Ordering::Relaxed),
			),

			degraded: Carrier::ContainerCount::New(
				self.degraded.load(Ordering::Relaxed),
			),

			timed_out: Carrier::ContainerCount::New(
				self.timed_out.load(Ordering::Relaxed),
			),

			cancelled: Carrier::ContainerCount::New(
				self.cancelled.load(Ordering::Relaxed),
			),

			rejected: Carrier::ContainerCount::New(
				self.rejected.load(Ordering::Relaxed),
			),

			stale_completions: Carrier::ContainerCount::New(
				self.stale_completions.load(Ordering::Relaxed),
			),

			retries: Carrier::ContainerCount::New(
				self.retries.load(Ordering::Relaxed),
			),
		}
	}
}
