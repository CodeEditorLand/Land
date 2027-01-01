//! # Reactor::Job::Counters: cumulative lifecycle counters of one broker
//!
//! ## Contract
//!
//! - Every field MUST be cumulative and monotonically non-decreasing.
//! - `submitted` MUST count admitted flights; `coalesced` MUST count duplicate
//!   requests that joined a live flight; `completed`, `failed`, `cancelled` and
//!   `timed_out` MUST count settlements of each kind.
//! - `rejected` MUST count submissions refused before admission (overload or
//!   closed); `stale` MUST count completions ignored for an unknown operation
//!   key or mismatched generation; `invalidated` MUST count live flights
//!   superseded by `invalidate` or `shutdown`.
//!
//! ## Limits
//!
//! - Counters are copied into `Snapshot` by value and never reset; they are not
//!   atomic themselves because only the single-owner session mutates them.

/// Lifecycle counters of one broker, copied into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Flights admitted to `Operations` (one per distinct live key).
	pub submitted: Carrier::ContainerCount,

	/// Duplicate requests that joined an existing in-flight flight.
	pub coalesced: Carrier::ContainerCount,

	/// Flights settled `Completed(Ok(_))`.
	pub completed: Carrier::ContainerCount,

	/// Flights settled with a job error (`Failed` or `Degraded`).
	pub failed: Carrier::ContainerCount,

	/// Flights settled `Cancelled`.
	pub cancelled: Carrier::ContainerCount,

	/// Flights settled `TimedOut`.
	pub timed_out: Carrier::ContainerCount,

	/// Submissions refused because the permit pool was full or the broker was
	/// closed.
	pub rejected: Carrier::ContainerCount,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub stale: Carrier::ContainerCount,

	/// Live flights superseded by `invalidate` or `shutdown`.
	pub invalidated: Carrier::ContainerCount,
}
