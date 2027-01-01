//! # LibraryStore::Test::Export::settle_refuses_an_empty_receipt_id: settle refuses an empty receipt id
//!
//! ## Contract
//!
//! - `Fn` pins the `settle_refuses_an_empty_receipt_id` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Workflow::Procedure::Settle::Fn(&Ran(), "").unwrap_err(),

		"a settled step needs a receipt id"
	);
}

use crate::Support::{
	Interface::Export::Ran::Fn as Ran,
	Shared::Fixture::Struct as Fixture,
};
