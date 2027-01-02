//! # Operational::Test::Context::With_Restores_Context_After_Panic: `With::Fn` MUST restore the previous context even when `<Work>` panics
//!
//! ## Contract
//!
//! - `With::Fn` MUST restore the previous context even when `<Work>` panics.
//!
//! ## Limits
//!
//! - The panic is caught locally; panic text is not inspected.

#[test]
fn Fn() {
	let Outer = Named("outer", 3);

	let Inner = Named("inner", 4);

	assert!(
		catch_unwind(AssertUnwindSafe(|| {
			let _ = With(Inner.clone(), || -> Result<(), String> {
				panic!("inner failed");
			});
		}))
		.is_err()
	);

	assert_eq!(Current(), Anonymous());

	With(Outer.clone(), || {
		assert!(
			catch_unwind(AssertUnwindSafe(|| {
				let _ = With(Inner, || -> Result<(), String> {
					panic!("inner failed");
				});
			}))
			.is_err()
		);

		assert_eq!(Current(), Outer);

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Current(), Anonymous());
}

use std::panic::{AssertUnwindSafe, catch_unwind};

use Operational::Context::{
	Current::Fn as Current,
	Type::Anonymous::Fn as Anonymous,
	With::Fn as With,
};

use super::Named::Fn as Named;
