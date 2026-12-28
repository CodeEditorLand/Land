//! # LibraryStore::Test::Seal::One_Of_Refuses_A_Value_Outside_The_Set: One Of Refuses A Value Outside The Set
//!
//! ## Contract
//!
//! - `Fn` pins the `One_Of_Refuses_A_Value_Outside_The_Set` case as authored.

#[test]
fn Fn() {

	assert!(
		Operational::Seal::One_Of::Fn(
			"rule",

			"R",

			"kind",

			"Not",

			&["Not", "All"]
		)
		.is_ok()
	);

	assert_eq!(
		Operational::Seal::One_Of::Fn(
			"rule",

			"R",

			"kind",

			"Maybe",

			&["Not", "All"],
		)
		.expect_err("an unknown value refuses"),

		"rule `R` has unknown kind `Maybe`"
	);
}

use std::path::Path;

use LibraryStore::{Foundation::Seal, Inventory::Mechanism};

use crate::Support::Shared::Scratch::Fn as Scratch;
