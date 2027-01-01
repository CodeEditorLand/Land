//! # Hosted::Backoff::Exponential: bounded doubling delay
//!
//! ## Contract
//!
//! - `Fn(<Attempt>, <Base>, <Maximum>) -> Duration`: `Base * 2^Attempt`,
//!   clamped to `Maximum`; `Attempt` is capped at 30 before shifting.
//! - `MUST` never panic, wrap or overflow: zero operands yield zero, a base at
//!   or above the maximum yields the maximum, and a multiplication overflow
//!   yields the maximum.
//!
//! ## Limits
//!
//! - Fixed doubling only; configurable multipliers and jitter stay with the
//!   caller.

use std::time::Duration;

/// Largest exponent applied: `2^30`, so the factor fits in `u32`.
pub const MAX_SHIFT: u32 = 30;

/// `Base * 2^min(Attempt, 30)` clamped to `Maximum`, saturating on overflow.
pub fn Fn(Attempt: u32, Base: Duration, Maximum: Duration) -> Duration {
	if Base.is_zero() || Maximum.is_zero() {
		return Duration::ZERO;
	}

	if Base >= Maximum {
		return Maximum;
	}

	let Factor = 1u32 << Attempt.min(MAX_SHIFT);

	match Base.checked_mul(Factor) {
		Some(Delay) => Delay.min(Maximum),

		None => Maximum,
	}
}
