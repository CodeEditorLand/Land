//! # Operational::Test::Context::With_Sets_Context_Restores_And_Propagates_Result: `With::Fn(<Context>, <Work>)` MUST make `<Context>` current for `<Work>`, return `<Work>`'s result unchanged and restore the previous context afterwards
//!
//! ## Contract
//!
//! - `With::Fn(<Context>, <Work>)` MUST make `<Context>` current for `<Work>`,
//!   return `<Work>`'s result unchanged and restore the previous context
//!   afterwards.
//!
//! ## Limits
//!
//! - One success and one error work item only.

#[test]
fn Fn() {
	let Outer = Named("outer", 7);

	assert_eq!(Current(), Anonymous());

	assert_eq!(
		With(Outer.clone(), || {
			assert_eq!(Current(), Outer);

			assert_eq!(Database(), "store-owner");

			Ok("value")
		})
		.expect("work succeeds"),
		"value"
	);

	assert_eq!(Current(), Anonymous());

	assert_eq!(
		With(Outer.clone(), || -> Result<&str, String> {
			Err(String::from("no"))
		}),
		Err(String::from("no"))
	);

	assert_eq!(Current(), Anonymous());
}

use Operational::Context::{
	Current::Fn as Current,
	Database::Fn as Database,
	Type::Anonymous::Fn as Anonymous,
	With::Fn as With,
};

use super::Named::Fn as Named;
