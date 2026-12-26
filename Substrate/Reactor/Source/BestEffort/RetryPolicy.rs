//! # Reactor::BestEffort::RetryPolicy: a bounded attempt budget with fixed backoff
//!
//! ## Contract
//!
//! - `MAX_ATTEMPTS` MUST be a finite constant (16).
//! - `new(max_attempts)` / `with_backoff(max_attempts, backoff)` MUST clamp
//!   `max_attempts` to `1..=MAX_ATTEMPTS`: zero becomes one and anything over
//!   the maximum becomes `MAX_ATTEMPTS`.
//! - `none()` MUST be a single attempt with no backoff; `Default` MUST equal
//!   `none()`.
//! - `max_attempts` MUST return the clamped bound; `backoff` MUST return the
//!   fixed delay slept between attempts.
//!
//! ## Limits
//!
//! - One fixed delay per retry; no exponential growth, jitter or per-error
//!   budgets.
//! - A policy is a value type and never schedules work itself.

/// The largest attempt budget any policy can hold.
pub const MAX_ATTEMPTS:u32 = 16;

/// A bounded attempt budget with an optional fixed backoff between attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {

	/// Clamped attempt bound, at least one.
	max_attempts:u32,

	/// Fixed delay slept between attempts.
	backoff:std::time::Duration,
}

impl RetryPolicy {

	/// Build a policy that tries at most `max_attempts` times (clamped to
	/// `1..=MAX_ATTEMPTS`) with no backoff.
	pub const fn new(max_attempts:u32) -> Self {
		Self {
			max_attempts:clamp_attempts(max_attempts),

			backoff:std::time::Duration::ZERO,
		}
	}

	/// Build a policy with a bounded attempt count and a fixed backoff slept
	/// between attempts.
	pub const fn with_backoff(
		max_attempts:u32,

		backoff:std::time::Duration,
	) -> Self {
		Self { max_attempts:clamp_attempts(max_attempts), backoff }
	}

	/// A single attempt with no backoff.
	pub const fn none() -> Self { Self::new(1) }

	/// The clamped attempt bound.
	pub const fn max_attempts(&self) -> u32 { self.max_attempts }

	/// The fixed delay slept between attempts.
	pub const fn backoff(&self) -> std::time::Duration { self.backoff }
}

impl Default for RetryPolicy {

	fn default() -> Self { Self::none() }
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
