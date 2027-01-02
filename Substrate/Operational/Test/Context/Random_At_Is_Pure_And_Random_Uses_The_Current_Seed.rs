//! # Operational::Test::Context::Random_At_Is_Pure_And_Random_Uses_The_Current_Seed: `Random_At::Fn(<Seed>, <Draw>)` MUST be pure and distinct across seeds and draws; `Random::Fn()` MUST match `Random_At::Fn(<Seed>, <Draw>)` for the current
//!
//! ## Contract
//!
//! - `Random_At::Fn(<Seed>, <Draw>)` MUST be pure and distinct across seeds and
//!   draws; `Random::Fn()` MUST match `Random_At::Fn(<Seed>, <Draw>)` for the
//!   current context.
//!
//! ## Limits
//!
//! - Two seeds and two draws only.

#[test]
fn Fn() {
	assert_eq!(Random_At(42, 0), Random_At(42, 0));

	assert_ne!(Random_At(42, 0), Random_At(42, 1));

	assert_ne!(Random_At(42, 0), Random_At(43, 0));

	With(Named("seed", 7), || {
		assert_eq!(Random(), Random_At(7, 0));

		assert_eq!(Random(), Random_At(7, 1));

		Ok(())
	})
	.expect("draws");
}

use Operational::Context::{
	Random::Fn as Random,
	Random_At::Fn as Random_At,
	With::Fn as With,
};

use super::Named::Fn as Named;
