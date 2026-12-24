//! # LibraryStore::Test::Seal::Require_Names_The_Missing_Field: Require Names The Missing Field
//!
//! ## Contract
//!
//! - `Fn` pins the `Require_Names_The_Missing_Field` case as authored.

#[test]
fn Fn() {
	assert!(
		Operational::Seal::Require::Fn("a rule", &[("Id", "r"), ("Target", "t")])
			.is_ok()
	);

	let Error =
		Operational::Seal::Require::Fn("a rule", &[("Id", "r"), ("Target", "")])
			.expect_err("an empty field refuses");

	assert_eq!(Error, "a rule needs a Target");
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;
