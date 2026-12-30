//! # Operational::Test::Context::Named: a named test context
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Seed>) -> Type::Struct` MUST build an anonymous context named
//!   for the test with `Database = "store-owner"` and the given seed.
//!
//! ## Limits
//!
//! - Test helper only.

pub(super) fn Fn(Name:&str, Seed:u64) -> Type {

	let mut Out = Type::Anonymous();

	Out.Sender = Name.to_string();

	Out.Database = "store-owner".to_string();

	Out.Seed = Seed;

	Out
}

use Operational::Context::Type::Struct as Type;
