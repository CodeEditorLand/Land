//! # Reactor::Operation::RetryPolicy: a bounded attempt budget with fixed or exponential backoff
//!
//! ## Contract
//!
//! - `MAX_ATTEMPTS` MUST be a finite constant (16).
//! - `new(max_attempts)` / `with_backoff(max_attempts, backoff)` /
//!   `with_exponential_backoff(max_attempts, base, maximum)` MUST clamp
//!   `max_attempts` to `1..=MAX_ATTEMPTS`: zero becomes one and anything over
//!   the maximum becomes `MAX_ATTEMPTS`.
//! - `none()` MUST be a single attempt with no backoff; `Default` MUST equal
//!   `none()`.
//! - `best_effort()` MUST mark the policy so exhausted retries settle as
//!   `Outcome::Degraded` instead of `Outcome::Failed`.
//! - `backoff()` MUST return the fixed delay (or the exponential base delay);
//!   `max_backoff()` MUST return the largest delay the policy can sleep.
//! - `backoff_for_attempt(attempt)` MUST return the delay after the 1-based
//!   failed `attempt`: the fixed `backoff` for a fixed policy, and
//!   `Hosted::Backoff::Exponential::Fn(attempt - 1, base, maximum)` for an
//!   exponential policy (the first retry waits `base`, then doubles, clamped to
//!   `maximum`).
//! - As an `AttemptPolicy<E>`, `RetryPolicy` MUST retry every error; a policy
//!   that classifies errors implements `AttemptPolicy<E>` itself.
//!
//! ## Limits
//!
//! - Backoff is deterministic: no jitter and no randomness. Error
//!   classification and per-error budgets belong to the caller's
//!   `AttemptPolicy`.

use std::time::Duration;

use super::AttemptPolicy;

/// The largest attempt budget an operation `RetryPolicy` accepts.
pub const MAX_ATTEMPTS:u32 = 16;

/// A bounded attempt budget with a fixed or exponential backoff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {

	/// Clamped attempt bound, at least one.
	max_attempts:u32,

	/// Fixed delay, or the base delay for an exponential policy.
	backoff:Duration,

	/// Largest delay an exponential policy sleeps; equal to `backoff` for a
	/// fixed policy.
	max_backoff:Duration,

	/// Whether the delay doubles from `backoff` up to `max_backoff`.
	exponential:bool,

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

			max_backoff:Duration::ZERO,

			exponential:false,

			best_effort:false,
		}
	}

	/// Build a policy with a bounded attempt count and a fixed backoff slept
	/// between attempts.
	pub const fn with_backoff(max_attempts:u32, backoff:Duration) -> Self {
		Self {
			max_attempts:clamp_attempts(max_attempts),

			backoff,

			max_backoff:backoff,

			exponential:false,

			best_effort:false,
		}
	}

	/// Build a policy with a bounded attempt count and deterministic
	/// exponential backoff: the delay after failed attempt `n` is
	/// `base * 2^(n - 1)` clamped to `maximum` by
	/// `Hosted::Backoff::Exponential::Fn`. A zero `base` or zero `maximum`
	/// sleeps zero, and `base` at or above `maximum` sleeps `maximum`.
	pub const fn with_exponential_backoff(
		max_attempts:u32,

		base:Duration,

		maximum:Duration,
	) -> Self {
		Self {
			max_attempts:clamp_attempts(max_attempts),

			backoff:base,

			max_backoff:maximum,

			exponential:true,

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

	/// The fixed delay slept between attempts, or the exponential base delay.
	pub const fn backoff(&self) -> Duration { self.backoff }

	/// The largest delay the policy can sleep between attempts.
	pub const fn max_backoff(&self) -> Duration { self.max_backoff }

	/// The delay slept before retrying after the given 1-based failed attempt.
	///
	/// Fixed policies return [`backoff`](Self::backoff) for every attempt.
	/// Exponential policies delegate to `Hosted::Backoff::Exponential::Fn`
	/// with exponent `attempt - 1`, so the first retry waits the base delay,
	/// then the delay doubles until it reaches [`max_backoff`](Self::max_backoff).
	/// The computation is total and deterministic (no jitter).
	pub fn backoff_for_attempt(&self, attempt:u32) -> Duration {
		if self.exponential {
			Hosted::Backoff::Exponential::Fn(
				attempt.saturating_sub(1),

				self.backoff,

				self.max_backoff,
			)
		} else {
			self.backoff
		}
	}

	/// Whether the operation is best-effort.
	pub const fn is_best_effort(&self) -> bool { self.best_effort }
}

impl Default for RetryPolicy {

	fn default() -> Self { Self::none() }
}

impl<E> AttemptPolicy<E> for RetryPolicy {

	fn max_attempts(&self) -> u32 { self.max_attempts }

	fn backoff(&self) -> Duration { self.backoff }

	fn backoff_for_attempt(&self, attempt:u32) -> Duration {
		RetryPolicy::backoff_for_attempt(self, attempt)
	}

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
