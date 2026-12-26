//! # LibraryStore::Test::Export::receipt_refuses_an_empty_plan: receipt refuses an empty plan
//!
//! ## Contract
//!
//! - `Fn` pins the `receipt_refuses_an_empty_plan` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Workflow::Procedure::Receipt::Fn(&[]).unwrap_err(),

		"a procedure receipt needs steps"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
