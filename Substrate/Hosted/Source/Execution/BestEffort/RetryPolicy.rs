//! # Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy: a bounded attempt budget with fixed or exponential backoff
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
//! - `best_effort()` MUST mark the policy so a consuming runtime whose failure
//!   outcome distinguishes degradation can settle exhausted retries as
//!   degraded; `is_best_effort()` MUST return that flag and it MUST default to
//!   `false`. The flag is metadata: this module's `Attempt` helper still
//!   reports `Failed` on exhaustion because `Outcome::Degraded` carries a
//!   fallback value.
//! - `max_attempts` MUST return the clamped bound; `backoff` MUST return the
//!   fixed delay (or the exponential base delay); `max_backoff` MUST return the
//!   largest delay the policy can sleep.
//! - `backoff_for_attempt(attempt)` MUST return the delay after the 1-based
//!   failed `attempt`: the fixed `backoff` for a fixed policy, and
//!   `crate::Backoff::Exponential::Fn(attempt - 1, base, maximum)` for an
//!   exponential policy (the first retry waits `base`, then doubles, clamped to
//!   `maximum`).
//!
//! ## Limits
//!
//! - Backoff is deterministic: no jitter and no randomness. Per-error budgets
//!   belong to the caller.
//! - A policy is a value type and never schedules work itself. The
//!   `best_effort` flag is read by consumers (for example Reactor's
//!   `AttemptPolicy` implementation); `Attempt::run` always reports `Failed` on
//!   exhaustion.

/// The largest attempt budget any policy can hold.
pub const MAX_ATTEMPTS: u32 = 16;

/// A bounded attempt budget with a fixed or exponential backoff between
/// attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
	/// Clamped attempt bound, at least one.
	max_attempts: u32,

	/// Fixed delay, or the base delay for an exponential policy.
	backoff: std::time::Duration,

	/// Largest delay an exponential policy sleeps; equal to `backoff` for a
	/// fixed policy.
	max_backoff: std::time::Duration,

	/// Whether the delay doubles from `backoff` up to `max_backoff`.
	exponential: bool,

	/// Whether a consuming runtime settles exhausted retries as degraded.
	best_effort: bool,
}

impl RetryPolicy {
	/// Build a policy that tries at most `max_attempts` times (clamped to
	/// `1..=MAX_ATTEMPTS`) with no backoff.
	pub const fn new(max_attempts: u32) -> Self {
		Self {
			max_attempts: clamp_attempts(max_attempts),

			backoff: std::time::Duration::ZERO,

			max_backoff: std::time::Duration::ZERO,

			exponential: false,

			best_effort: false,
		}
	}

	/// Build a policy with a bounded attempt count and a fixed backoff slept
	/// between attempts.
	pub const fn with_backoff(
		max_attempts: u32,

		backoff: std::time::Duration,
	) -> Self {
		Self {
			max_attempts: clamp_attempts(max_attempts),

			backoff,

			max_backoff: backoff,

			exponential: false,

			best_effort: false,
		}
	}

	/// Build a policy with a bounded attempt count and deterministic
	/// exponential backoff: the delay after failed attempt `n` is
	/// `base * 2^(n - 1)` clamped to `maximum` by
	/// `crate::Backoff::Exponential::Fn`. A zero `base` or zero `maximum`
	/// sleeps zero, and `base` at or above `maximum` sleeps `maximum`.
	pub const fn with_exponential_backoff(
		max_attempts: u32,

		base: std::time::Duration,

		maximum: std::time::Duration,
	) -> Self {
		Self {
			max_attempts: clamp_attempts(max_attempts),

			backoff: base,

			max_backoff: maximum,

			exponential: true,

			best_effort: false,
		}
	}

	/// A single attempt with no backoff.
	pub const fn none() -> Self { Self::new(1) }

	/// Mark the policy best-effort: a consuming runtime that distinguishes
	/// degradation settles exhausted retries as degraded instead of failed.
	pub const fn best_effort(mut self) -> Self {
		self.best_effort = true;

		self
	}

	/// The clamped attempt bound.
	pub const fn max_attempts(&self) -> u32 { self.max_attempts }

	/// The fixed delay slept between attempts, or the exponential base delay.
	pub const fn backoff(&self) -> std::time::Duration { self.backoff }

	/// The largest delay the policy can sleep between attempts.
	pub const fn max_backoff(&self) -> std::time::Duration { self.max_backoff }

	/// The delay slept before retrying after the given 1-based failed attempt.
	///
	/// Fixed policies return [`backoff`](Self::backoff) for every attempt.
	/// Exponential policies delegate to `crate::Backoff::Exponential::Fn`
	/// with exponent `attempt - 1`, so the first retry waits the base delay,
	/// then the delay doubles until it reaches
	/// [`max_backoff`](Self::max_backoff). The computation is total and
	/// deterministic (no jitter).
	pub fn backoff_for_attempt(&self, attempt: u32) -> std::time::Duration {
		if self.exponential {
			crate::Backoff::Exponential::Fn(
				attempt.saturating_sub(1),
				self.backoff,
				self.max_backoff,
			)
		} else {
			self.backoff
		}
	}

	/// Whether the policy is marked best-effort.
	pub const fn is_best_effort(&self) -> bool { self.best_effort }
}

impl Default for RetryPolicy {
	fn default() -> Self { Self::none() }
}

/// Clamp an attempt request into `1..=MAX_ATTEMPTS`.
const fn clamp_attempts(max_attempts: u32) -> u32 {
	if max_attempts < 1 {
		1
	} else if max_attempts > MAX_ATTEMPTS {
		MAX_ATTEMPTS
	} else {
		max_attempts
	}
}
