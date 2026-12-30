//! # Reactor::Job::JobError: why a job submission or control request failed
//!
//! ## Contract
//!
//! - The vocabulary MUST be closed: `Failed`, `Degraded`, `Cancelled`,
//!   `TimedOut`, `Overloaded`, `Superseded`, `Shutdown` and `Closed`.
//! - `Failed` MUST carry the job's error; `Degraded` MUST carry the last error
//!   of a best-effort job; `Cancelled` and `TimedOut` MUST mirror the operation
//!   control outcomes.
//! - `Overloaded` MUST mean every permit was held and the factory never ran;
//!   `Superseded` MUST mean `invalidate` superseded the live flight; `Shutdown`
//!   MUST mean shutdown superseded it; `Closed` MUST mean the broker was
//!   already closed or its reply channel is gone.
//!
//! ## Limits
//!
//! - The caller-facing error only; the session's ledger records the matching
//!   `RecordKind` without carrying `E`.

/// Why a job submission or control request did not yield a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobError<E> {

	/// The job returned an error or settled `Failed`.
	Failed(E),

	/// A best-effort job exhausted its attempts; carries the last error.
	Degraded(E),

	/// The job was cancelled before producing a value.
	Cancelled,

	/// The job exceeded the total deadline.
	TimedOut,

	/// Every in-flight permit was held; the job was never started.
	Overloaded,

	/// The live flight was superseded by `invalidate`.
	Superseded,

	/// The broker shut down before the flight settled.
	Shutdown,

	/// The broker was closed or its reply channel is gone.
	Closed,
}
