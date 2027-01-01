//! # Operational::Test::Context::Named: a named test context row
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Seed>) -> Type::OperationalContextRow` MUST build an
//!   anonymous context row named for the test with `Database = "store-owner"`
//!   and the given seed.
//!
//! ## Limits
//!
//! - Test helper only.

pub(super) fn Fn(Name: &str, Seed: u64) -> Type {
	let mut Out = Anonymous::Fn();

	Out.Body.Sender = Name.to_string();

	Out.Body.Database = "store-owner".to_string();

	Out.Body.Seed = Seed;

	Out
}

use Operational::Context::Type::{Anonymous, OperationalContextRow as Type};
