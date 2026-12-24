//! # Operational::Test::Context::Nested_With_Restores_The_Outer_Context
//!
//! ## Contract
//!
//! - A nested `With::Fn` MUST restore the outer context when it ends.
//!
//! ## Limits
//!
//! - Two nested scopes only.

use Operational::Context::Current::Fn as Current;

use Operational::Context::Type::Struct as Type;

use Operational::Context::With::Fn as With;

use super::Named::Fn as Named;

#[test]
fn Fn() {
	let Outer = Named("outer", 1);

	let Inner = Named("inner", 2);

	With(Outer.clone(), || {
		assert_eq!(Current(), Outer);

		With(Inner.clone(), || {
			assert_eq!(Current(), Inner);

			Ok(())
		})
		.expect("inner succeeds");

		assert_eq!(Current(), Outer);

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Current(), Type::Anonymous());
}
