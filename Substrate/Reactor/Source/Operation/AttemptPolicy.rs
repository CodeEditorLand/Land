//! # Reactor::Operation::AttemptPolicy: the retry and best-effort policy hook
//!
//! ## Contract
//!
//! - `max_attempts` MUST return the total attempt bound; zero MUST be treated
//!   as one by the runtime.
//! - `backoff` MUST return the fixed delay slept before retrying after a failed
//!   attempt; the default is zero (no sleep).
//! - `backoff_for_attempt` MUST return the delay slept before retrying after
//!   the given 1-based failed attempt; the default delegates to `backoff`, so
//!   every existing policy keeps its fixed delay.
//! - `should_retry` MUST decide whether a failed attempt with the given error
//!   may be retried while attempts remain.
//! - `is_best_effort` MUST decide whether the final failure settles as
//!   `Outcome::Degraded` (true) or `Outcome::Failed` (false).
//!
//! ## Limits
//!
//! - A generic hook, not an object-safe trait: callers implement it for a
//!   policy type specific to their error type `E`.
//! - `Hosted::Execution::BestEffort` plugs in by implementing this trait on an
//!   adapter that delegates `max_attempts` / `backoff_for_attempt` to
//!   `BestEffort::RetryPolicy` and `should_retry` to
//!   `BestEffort::Retryable::is_retryable`. An adapter that only delegates
//!   `backoff` keeps the fixed delay; it must forward `backoff_for_attempt` to
//!   preserve an exponential schedule.

use std::time::Duration;

/// Policy hook for bounded retries of one operation attempt sequence.
pub trait AttemptPolicy<E>: Send + Sync + 'static {

	/// Maximum number of attempts; zero is treated as one.
	fn max_attempts(&self) -> u32;

	/// Delay slept before retrying after a failed attempt.
	fn backoff(&self) -> Duration { Duration::ZERO }

	/// Delay slept before retrying after the given 1-based failed attempt.
	///
	/// `attempt` is the attempt that just failed (`1` is the delay between the
	/// first and second attempt). The default returns [`backoff`](Self::backoff)
	/// for every attempt, preserving fixed-delay behavior.
	fn backoff_for_attempt(&self, _attempt:u32) -> Duration { self.backoff() }

	/// Whether a failed attempt with `error` should be retried while attempts
	/// remain.
	fn should_retry(&self, error:&E) -> bool;

	/// Whether the final failure settles as `Degraded` instead of `Failed`.
	fn is_best_effort(&self) -> bool { false }
}
