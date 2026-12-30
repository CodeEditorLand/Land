//! # LibraryStore::Test::Seal::Sealed_Compares_Stored_And_Computed: Sealed Compares Stored And Computed
//!
//! ## Contract
//!
//! - `Fn` pins the `Sealed_Compares_Stored_And_Computed` case as authored.

#[test]
fn Fn() {

	assert!(Operational::Seal::Sealed::Fn("rule", "R", "abc", "abc").is_ok());

	assert_eq!(
		Operational::Seal::Sealed::Fn("rule", "R", "abc", "def")
			.expect_err("a mismatched digest refuses"),

		"rule `R` digest `abc` != computed `def`"
	);
}

use std::path::Path;

use LibraryStore::{Foundation::Seal, Inventory::Mechanism};

use crate::Support::Shared::Scratch::Fn as Scratch;
