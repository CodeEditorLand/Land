//! # LibraryStore::Test::Export::settle_refuses_an_empty_plan: settle refuses an empty plan
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_an_empty_plan` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Workflow::Procedure::Settle::Fn(
			&[],

			"debug-mountain-abc"
		)
		.unwrap_err(),

		"a procedure plan needs steps"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
