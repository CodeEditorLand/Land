//! # Operational::Test::Context::Nested_With_Restores_The_Outer_Context: a nested `With::Fn` MUST restore the outer context when it ends
//!
//! ## Contract
//!
//! - A nested `With::Fn` MUST restore the outer context when it ends.
//!
//! ## Limits
//!
//! - Two nested scopes only.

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

	assert_eq!(Current(), Anonymous());
}

use Operational::Context::{
	Current::Fn as Current,
	Type::Anonymous::Fn as Anonymous,
	With::Fn as With,
};

use super::Named::Fn as Named;
