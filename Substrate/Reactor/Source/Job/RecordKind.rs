//! # Reactor::Job::RecordKind: closed outcome vocabulary of one ledger row
//!
//! ## Contract
//!
//! - The vocabulary MUST be closed: `Completed`, `Failed`, `Cancelled`,
//!   `TimedOut`, `Invalidated`, `Stale` and `Rejected`.
//! - `Completed` MUST mean the job returned `Ok(value)`; `Failed` MUST cover
//!   the job returning an error (`Failed` and `Degraded` operation outcomes);
//!   `Cancelled` and `TimedOut` MUST mirror the operation control outcomes;
//!   `Invalidated` MUST mark a live flight superseded by `invalidate` or
//!   `shutdown`; `Stale` MUST mark a completion for an operation key or
//!   generation no longer live; `Rejected` MUST mark a submission refused
//!   before admission.
//!
//! ## Limits
//!
//! - A value vocabulary only; ledger rows and counters use it to classify one
//!   transition, they do not schedule anything.

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordKind {

	/// The job returned `Ok(value)`.
	Completed,

	/// The job returned an error, failed or degraded.
	Failed,

	/// The job was cancelled before settlement.
	Cancelled,

	/// The job exceeded its total deadline.
	TimedOut,

	/// A live flight was superseded by `invalidate` or `shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,

	/// A submission was refused before admission.
	Rejected,
}
