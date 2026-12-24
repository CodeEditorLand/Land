//! # Operational::Test::Context::With_Sets_Context_Restores_And_Propagates_Result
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

	assert_eq!(Current(), Type::Anonymous());

	assert_eq!(
		With(Outer.clone(), || {
			assert_eq!(Current(), Outer);

			assert_eq!(Database(), "store-owner");

			Ok("value")
		})
		.expect("work succeeds"),
		"value"
	);

	assert_eq!(Current(), Type::Anonymous());

	assert_eq!(
		With(Outer.clone(), || -> Result<&str, String> {
			Err(String::from("no"))
		}),
		Err(String::from("no"))
	);

	assert_eq!(Current(), Type::Anonymous());
}

use Operational::Context::Current::Fn as Current;

use Operational::Context::Database::Fn as Database;

use Operational::Context::Type::Struct as Type;

use Operational::Context::With::Fn as With;

use super::Named::Fn as Named;
