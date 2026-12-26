//! # Reactor::Operation::Outcome: how one operation settled
//!
//! ## Contract
//!
//! - `Outcome<T, E>` MUST have exactly five variants: `Completed(T)`,
//!   `Failed(E)`, `Degraded(E)`, `Cancelled` and `TimedOut`.
//! - `Completed` carries the produced value; `Failed` and `Degraded` carry the
//!   error of the final attempt (`Degraded` only when a best-effort policy
//!   exhausted its retries).
//! - `is_result` MUST be true for `Completed`, `Failed` and `Degraded`, and
//!   false for the control outcomes `Cancelled` and `TimedOut`.
//!
//! ## Limits
//!
//! - A value vocabulary only; it does not schedule, retry or deliver anything
//!   by itself.

/// How one operation settled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome<T, E> {

	/// The operation produced its value.
	Completed(T),

	/// The operation failed and will not be retried.
	Failed(E),

	/// A best-effort operation exhausted its attempts; carries the last error.
	Degraded(E),

	/// The operation was cancelled before it produced an outcome.
	Cancelled,

	/// The operation exceeded its deadline before it produced an outcome.
	TimedOut,
}

impl<T, E> Outcome<T, E> {

	/// Whether this outcome carries a produced result (`Completed`,
	/// `Failed` or `Degraded`) rather than a control signal (`Cancelled`,
	/// `TimedOut`).
	pub fn is_result(&self) -> bool {
		matches!(self, Self::Completed(_) | Self::Failed(_) | Self::Degraded(_))
	}
}
