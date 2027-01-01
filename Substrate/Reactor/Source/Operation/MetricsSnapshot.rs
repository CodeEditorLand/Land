//! # Reactor::Operation::MetricsSnapshot: a copy of the runtime counters
//!
//! ## Contract
//!
//! - Every field MUST be a monotonically non-decreasing counter except
//!   `active`, which is the current number of live pending operations.
//! - `submitted` MUST count admitted operations; `rejected` MUST count
//!   `try_submit` refusals caused by the in-flight bound.
//! - `completed`, `failed`, `degraded`, `timed_out` and `cancelled` MUST count
//!   settled outcomes of each kind; `retries` MUST count attempts scheduled
//!   after a retryable failure; `stale_completions` MUST count late result
//!   settlements rejected for stale keys.
//!
//! ## Limits
//!
//! - A point-in-time copy of relaxed counters; fields are read independently
//!   and are not a transactional snapshot across counters.

/// A point-in-time copy of an operation runtime's atomic counters (every count
/// is a ContainerCount; 1 event = 1 C).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricsSnapshot {
	/// Operations admitted (permit acquired and slot inserted).
	pub submitted: Carrier::ContainerCount,

	/// Operations currently in flight.
	pub active: Carrier::ContainerCount,

	/// Settlements with `Outcome::Completed`.
	pub completed: Carrier::ContainerCount,

	/// Settlements with `Outcome::Failed`.
	pub failed: Carrier::ContainerCount,

	/// Settlements with `Outcome::Degraded`.
	pub degraded: Carrier::ContainerCount,

	/// Settlements with `Outcome::TimedOut`.
	pub timed_out: Carrier::ContainerCount,

	/// Settlements with `Outcome::Cancelled` (including dropped handles).
	pub cancelled: Carrier::ContainerCount,

	/// Admissions refused because every in-flight permit was taken.
	pub rejected: Carrier::ContainerCount,

	/// Late result settlements rejected for a stale key.
	pub stale_completions: Carrier::ContainerCount,

	/// Attempts scheduled after a retryable failure.
	pub retries: Carrier::ContainerCount,
}
