//! # LibraryStore::Test::Export::settle_refuses_an_empty_plan: settle refuses an empty plan
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_an_empty_plan` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;

#[test]
fn Fn() {
	let Fault =
		LibraryStore::Workflow::Procedure::Settle::Fn(&[], "debug-mountain-abc").unwrap_err();

	assert_eq!(Fault, "a procedure plan needs steps");
}
