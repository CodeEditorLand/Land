//! # Reactor::Job::RecordCause: why a ledger row or settlement has its kind
//!
//! ## Contract
//!
//! - The vocabulary MUST be closed: `Completed`, `Failed`, `Cancelled`,
//!   `TimedOut`, `Superseded`, `Shutdown`, `Stale`, `Overloaded` and `Closed`.
//! - `Completed` MUST mean the job returned `Ok(value)`; `Failed` MUST mean the
//!   job returned an error (`Failed` or `Degraded`); `Cancelled` and `TimedOut`
//!   MUST mirror the operation control outcomes.
//! - `Superseded` MUST distinguish an `invalidate` supersession from a
//!   `Shutdown` supersession; `Stale` MUST mark a completion for an operation
//!   key or generation no longer live; `Overloaded` and `Closed` MUST mark the
//!   two refusal reasons before admission.
//!
//! ## Limits
//!
//! - `RecordCause` refines `RecordKind` for domain projections (for example to
//!   format a cancellation or shutdown message); it carries no error payload
//!   (`Record::error` does).

/// Why a ledger row or settlement has its `RecordKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordCause {

	/// The job returned `Ok(value)`.
	Completed,

	/// The job returned an error (`Failed` or `Degraded`).
	Failed,

	/// The job was cancelled before settlement.
	Cancelled,

	/// The job exceeded its total deadline.
	TimedOut,

	/// A live flight was superseded by `invalidate`.
	Superseded,

	/// A live flight was superseded by `shutdown`.
	Shutdown,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,

	/// A submission was refused because every permit was held.
	Overloaded,

	/// A submission was refused because the broker was closed.
	Closed,
}
