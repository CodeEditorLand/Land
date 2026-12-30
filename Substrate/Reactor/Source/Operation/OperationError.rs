//! # Reactor::Operation::OperationError: why an operation handle has no value
//!
//! ## Contract
//!
//! - `Failed(E)` MUST mirror `Outcome::Failed(E)`; `Degraded(E)` MUST mirror
//!   `Outcome::Degraded(E)`; `Cancelled` and `TimedOut` MUST mirror the control
//!   outcomes of the same name.
//! - `Lost` MUST be returned only when the reply channel closed without
//!   delivering an outcome.
//!
//! ## Limits
//!
//! - The caller-facing error only; the proactor receives `Outcome` instead.

/// Why an operation handle did not yield a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperationError<E> {

	/// The operation failed on its final attempt.
	Failed(E),

	/// A best-effort operation exhausted its attempts; carries the last error.
	Degraded(E),

	/// The operation was cancelled before it produced a value.
	Cancelled,

	/// The operation exceeded its timeout before it produced a value.
	TimedOut,

	/// The reply channel closed without delivering an outcome.
	Lost,
}
