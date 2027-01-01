//! # Hosted::Execution::Metrics: lane admission, blocking and spawn snapshots
//!
//! ## Contract
//!
//! - `LaneSnapshot` carries `Capacity`, `Active` (held permits), `Waiting`
//!   (callers awaiting admission), `Submitted`, `Completed`, `Panicked`,
//!   `Dropped`, `Rejected` (refused try-admissions) and `Blocking` (blocking
//!   tasks admitted) counters for one lane.
//! - `Snapshot::Of(Lane)` returns the lane's snapshot; `Tracked` is the number
//!   of admitted async or blocking tasks currently in flight and `Direct` is
//!   the number of owned (already-bounded) detached spawns since handle
//!   creation.
//! - Counters are relaxed atomics: monotonic totals are exact per counter, but
//!   a snapshot is not a single linearizable instant across lanes.
//!
//! ## Limits
//!
//! - Metrics are observability only; no admission decision reads them.
//! - `Completed`, `Panicked` and `Dropped` count task settlement once each;
//!   `Dropped` means the task future was dropped without completing or
//!   panicking (for example, runtime shutdown or an abort).
//! - `Direct` counts spawns admitted outside a lane permit because their owner
//!   already bounds them; it is not an admission counter.

/// Admission and settlement metrics for one lane.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LaneSnapshot {
	/// Permits configured for this lane.
	pub Capacity: usize,

	/// Permits currently held by admitted tasks.
	pub Active: usize,

	/// Callers currently awaiting a permit for this lane.
	pub Waiting: usize,

	/// Tasks admitted to this lane since handle creation.
	pub Submitted: u64,

	/// Admitted tasks that completed normally.
	pub Completed: u64,

	/// Admitted tasks whose future unwound with a panic.
	pub Panicked: u64,

	/// Admitted tasks whose future was dropped without completing.
	pub Dropped: u64,

	/// Try-admissions refused because the lane was full.
	pub Rejected: u64,

	/// Blocking tasks admitted on this lane.
	pub Blocking: u64,
}

/// Metrics snapshot across all three lanes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
	/// `Interactive` lane metrics.
	pub Interactive: LaneSnapshot,

	/// `Normal` lane metrics.
	pub Normal: LaneSnapshot,

	/// `Background` lane metrics.
	pub Background: LaneSnapshot,

	/// Admitted async or blocking tasks currently in flight.
	pub Tracked: usize,

	/// Owned (already-bounded) detached spawns since handle creation.
	pub Direct: u64,
}

impl Snapshot {
	/// Returns the snapshot for `Lane`.
	pub fn Of(&self, Lane: Lane) -> LaneSnapshot {
		match Lane {
			Lane::Interactive => self.Interactive,

			Lane::Normal => self.Normal,

			Lane::Background => self.Background,
		}
	}
}

use super::Lane::ExecutionLane as Lane;
