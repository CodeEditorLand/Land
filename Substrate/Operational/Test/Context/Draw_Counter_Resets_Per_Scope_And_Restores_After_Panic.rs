//! # Operational::Test::Context::Draw_Counter_Resets_Per_Scope_And_Restores_After_Panic: the deterministic draw counter MUST start at zero in each `With::Fn` scope, advance per `Random::Fn()` call and be restored with the previous scope, even after a panic
//!
//! ## Contract
//!
//! - The deterministic draw counter MUST start at zero inside each `With::Fn`
//!   scope, advance per `Random::Fn()` call, and be restored with the previous
//!   scope, including after a panic.
//!
//! ## Limits
//!
//! - One nested scope and one caught panic only.

#[test]
fn Fn() {
	let Outer = Named("outer", 7);

	let Inner = Named("inner", 9);

	With(Outer, || {
		assert_eq!(Random(), Random_At(7, 0));

		With(Inner, || {
			assert_eq!(Random(), Random_At(9, 0));

			assert_eq!(Random(), Random_At(9, 1));

			Ok(())
		})
		.expect("inner succeeds");

		assert_eq!(Random(), Random_At(7, 1));

		assert!(
			catch_unwind(AssertUnwindSafe(|| {
				let _ = With(Named("inner", 9), || -> Result<(), String> {
					panic!("inner failed");
				});
			}))
			.is_err()
		);

		assert_eq!(Random(), Random_At(7, 2));

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Current(), Anonymous());

	assert_eq!(Random(), Random_At(0, 0));
}

use std::panic::{AssertUnwindSafe, catch_unwind};

use Operational::Context::{
	Current::Fn as Current,
	Random::Fn as Random,
	Random_At::Fn as Random_At,
	Type::Anonymous::Fn as Anonymous,
	With::Fn as With,
};

use super::Named::Fn as Named;
