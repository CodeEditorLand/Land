//! # Hosted::Execution::BestEffort::Attempted::Attempted: an outcome plus its attempt count
//!
//! ## Contract
//!
//! - `Attempted<T, E>` MUST carry the `outcome`, the number of `attempts` spent
//!   (at least one) and the `last_error` when the final attempt failed.
//! - `retried` MUST be `attempts - 1` (zero for a first-attempt result).
//! - `into_outcome` MUST return the outcome alone; `into_parts` MUST return the
//!   outcome, the attempt count and the last error.
//! - `is_ok` MUST mirror `outcome.is_ok()`.
//!
//! ## Limits
//!
//! - A value type; it does not retry anything by itself.

/// The result of running an operation under a bounded retry policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempted<T, E> {
	/// What the bounded operation produced.
	pub outcome: super::Outcome::Outcome<T>,

	/// How many attempts were spent, at least one.
	pub attempts: u32,

	/// The final error when the outcome is `Failed`.
	pub last_error: Option<E>,
}

impl<T, E> Attempted<T, E> {
	/// The number of attempts spent.
	pub fn attempts(&self) -> u32 { self.attempts }

	/// The number of extra attempts after the first one.
	pub fn retried(&self) -> u32 { self.attempts.saturating_sub(1) }

	/// Whether the outcome is a non-loss result.
	pub fn is_ok(&self) -> bool { self.outcome.is_ok() }

	/// Borrow the outcome.
	pub fn outcome(&self) -> &super::Outcome::Outcome<T> { &self.outcome }

	/// Discard the attempt count and error, keeping only the outcome.
	pub fn into_outcome(self) -> super::Outcome::Outcome<T> { self.outcome }

	/// Take the outcome, attempt count and final error apart.
	pub fn into_parts(self) -> (super::Outcome::Outcome<T>, u32, Option<E>) {
		(self.outcome, self.attempts, self.last_error)
	}
}
