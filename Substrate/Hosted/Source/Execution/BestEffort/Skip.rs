//! # Hosted::Execution::BestEffort::Skip::Skip: the skipped-predicate decision helper
//!
//! ## Contract
//!
//! - `Skip::guard(condition, value, reason)` MUST return `Delivered { value }`
//!   when `condition` is true and `Skipped { reason }` when it is false.
//! - `Skip::filter(value, predicate, reason)` MUST return `Delivered { value }`
//!   when `predicate(&value)` is true and `Skipped { reason }` when it is
//!   false.
//! - Neither helper may drop, mutate or inspect the value beyond calling the
//!   predicate.
//!
//! ## Limits
//!
//! - A pure decision helper; callers decide what a skipped item means and
//!   record it in their own counters.

/// The skipped-predicate decision helper.
#[derive(Debug, Clone, Copy, Default)]
pub struct Skip;

impl Skip {
	/// Pass `value` through when `condition` holds, otherwise skip it with
	/// `reason`.
	pub fn guard<T>(
		condition: bool,

		value: T,

		reason: impl Into<String>,
	) -> super::Outcome::Outcome<T> {
		if condition {
			super::Outcome::Outcome::delivered(value)
		} else {
			super::Outcome::Outcome::skipped(reason)
		}
	}

	/// Pass `value` through when `predicate(&value)` holds, otherwise skip it
	/// with `reason`.
	pub fn filter<T, P>(
		value: T,

		predicate: P,

		reason: impl Into<String>,
	) -> super::Outcome::Outcome<T>
	where
		P: FnOnce(&T) -> bool, {
		if predicate(&value) {
			super::Outcome::Outcome::delivered(value)
		} else {
			super::Outcome::Outcome::skipped(reason)
		}
	}
}
