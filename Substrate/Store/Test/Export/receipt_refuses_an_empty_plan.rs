//! # LibraryStore::Test::Export::receipt_refuses_an_empty_plan: receipt refuses an empty plan
//!
//! ## Contract
//!
//! - `Fn` pins the `receipt_refuses_an_empty_plan` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;

#[test]
fn Fn() {
	let Fault = LibraryStore::Workflow::Procedure::Receipt::Fn(&[]).unwrap_err();

	assert_eq!(Fault, "a procedure receipt needs steps");
}
