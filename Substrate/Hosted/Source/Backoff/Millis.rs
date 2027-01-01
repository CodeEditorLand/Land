//! # Hosted::Backoff::Millis: bounded doubling delay in milliseconds
//!
//! ## Contract
//!
//! - `Fn(<Attempt>, <BaseMilliseconds>, <MaximumMilliseconds>) -> u64`: the
//!   whole-millisecond form of `super::Exponential::Fn`.
//! - `MUST` never panic, wrap or overflow; the result never exceeds
//!   `<MaximumMilliseconds>`.
//!
//! ## Limits
//!
//! - Whole milliseconds only; sub-millisecond precision stays with
//!   `super::Exponential::Fn`.

use std::time::Duration;

/// `BaseMilliseconds * 2^min(Attempt, 30)` clamped to `MaximumMilliseconds`.
pub fn Fn(
	Attempt: u32,

	BaseMilliseconds: u64,

	MaximumMilliseconds: u64,
) -> u64 {
	let Delay = super::Exponential::Fn(
		Attempt,
		Duration::from_millis(BaseMilliseconds),
		Duration::from_millis(MaximumMilliseconds),
	);

	Delay.as_millis().min(MaximumMilliseconds as u128) as u64
}
