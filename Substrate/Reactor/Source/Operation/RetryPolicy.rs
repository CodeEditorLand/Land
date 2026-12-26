//! # Reactor::Operation::RetryPolicy: a bounded attempt budget with fixed backoff
//!
//! ## Contract
//!
//! - `MAX_ATTEMPTS` MUST be a finite constant (16).
//! - `new(max_attempts)` / `with_backoff(max_attempts, backoff)` MUST clamp
//!   `max_attempts` to `1..=MAX_ATTEMPTS`: zero becomes one and anything over
//!   the maximum becomes `MAX_ATTEMPTS`.
//! - `none()` MUST be a single attempt with no backoff; `Default` MUST equal
//!   `none()`.
//! - `best_effort()` MUST mark the policy so exhausted retries settle as
//!   `Outcome::Degraded` instead of `Outcome::Failed`.
//! - As an `AttemptPolicy<E>`, `RetryPolicy` MUST retry every error; a policy
//!   that classifies errors implements `AttemptPolicy<E>` itself.
//!
//! ## Limits
//!
//! - One fixed delay per retry; no exponential growth, jitter or per-error
//!   budgets. Error classification belongs to the caller's `AttemptPolicy`.

use std::time::Duration;

use super::AttemptPolicy;

/// The largest attempt budget an operation `RetryPolicy` accepts.
pub const MAX_ATTEMPTS:u32 = 16;

/// A bounded attempt budget with an optional fixed backoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {

	/// Clamped attempt bound, at least one.
	max_attempts:u32,

	/// Fixed delay slept between attempts.
	backoff:Duration,

	/// Whether exhausted retries settle as `Degraded`.
	best_effort:bool,
}

impl RetryPolicy {

	/// Build a policy that tries at most `max_attempts` times (clamped to
	/// `1..=MAX_ATTEMPTS`) with no backoff.
	pub const fn new(max_attempts:u32) -> Self {
		Self {
			max_attempts:clamp_attempts(max_attempts),

			backoff:Duration::ZERO,

			best_effort:false,
		}
	}

	/// Build a policy with a bounded attempt count and a fixed backoff slept
	/// between attempts.
	pub const fn with_backoff(max_attempts:u32, backoff:Duration) -> Self {
		Self {
			max_attempts:clamp_attempts(max_attempts),

			backoff,

			best_effort:false,
		}
	}

	/// A single attempt with no backoff.
	pub const fn none() -> Self { Self::new(1) }

	/// Mark the operation best-effort: exhausted retries settle as `Degraded`
	/// instead of `Failed`.
	pub const fn best_effort(mut self) -> Self {
		self.best_effort = true;

		self
	}

	/// The clamped attempt bound.
	pub const fn max_attempts(&self) -> u32 { self.max_attempts }

	/// The fixed delay slept between attempts.
	pub const fn backoff(&self) -> Duration { self.backoff }

	/// Whether the operation is best-effort.
	pub const fn is_best_effort(&self) -> bool { self.best_effort }
}

impl Default for RetryPolicy {

	fn default() -> Self { Self::none() }
}

impl<E> AttemptPolicy<E> for RetryPolicy {

	fn max_attempts(&self) -> u32 { self.max_attempts }

	fn backoff(&self) -> Duration { self.backoff }

	fn should_retry(&self, _error:&E) -> bool { true }

	fn is_best_effort(&self) -> bool { self.best_effort }
}

/// Clamp an attempt request into `1..=MAX_ATTEMPTS`.
const fn clamp_attempts(max_attempts:u32) -> u32 {

	if max_attempts < 1 {
		1
	} else if max_attempts > MAX_ATTEMPTS {
		MAX_ATTEMPTS
	} else {
		max_attempts
	}
}
