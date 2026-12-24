//! # LibraryStore::Test::Seal::Sealed_Compares_Stored_And_Computed: Sealed Compares Stored And Computed
//!
//! ## Contract
//!
//! - `Fn` pins the `Sealed_Compares_Stored_And_Computed` case as authored.

#[test]
fn Fn() {
	assert!(Operational::Seal::Sealed::Fn("rule", "R", "abc", "abc").is_ok());

	let Error = Operational::Seal::Sealed::Fn("rule", "R", "abc", "def")
		.expect_err("a mismatched digest refuses");

	assert_eq!(Error, "rule `R` digest `abc` != computed `def`");
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;
