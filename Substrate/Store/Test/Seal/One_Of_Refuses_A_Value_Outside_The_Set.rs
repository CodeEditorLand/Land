//! # LibraryStore::Test::Seal::One_Of_Refuses_A_Value_Outside_The_Set: One Of Refuses A Value Outside The Set
//!
//! ## Contract
//!
//! - `Fn` pins the `One_Of_Refuses_A_Value_Outside_The_Set` case as authored.

#[test]
fn Fn() {
	assert!(
		Operational::Seal::One_Of::Fn("rule", "R", "kind", "Not", &["Not", "All"])
			.is_ok()
	);

	let Error = Operational::Seal::One_Of::Fn(
		"rule",
		"R",
		"kind",
		"Maybe",
		&["Not", "All"],
	)
	.expect_err("an unknown value refuses");

	assert_eq!(Error, "rule `R` has unknown kind `Maybe`");
}

use std::path::Path;
use LibraryStore::Inventory::Mechanism;
use LibraryStore::Foundation::Seal;
use crate::Support::Shared::Scratch::Fn as Scratch;
