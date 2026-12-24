//! # LibraryStore::Test::Export::settle_refuses_an_empty_receipt_id: settle refuses an empty receipt id
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_an_empty_receipt_id` case as authored.

#[test]
fn Fn() {
	let Steps = Ran();

	let Fault = LibraryStore::Workflow::Procedure::Settle::Fn(&Steps, "").unwrap_err();

	assert_eq!(Fault, "a settled step needs a receipt id");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Ran::Fn as Ran;
