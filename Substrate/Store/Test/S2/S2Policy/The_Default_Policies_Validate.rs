//! # LibraryStore::Test::S2Policy::The_Default_Policies_Validate: The Default Policies Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_Policies_Validate` case as authored.

#[test]
fn Fn() {

	let Row = S2::Family::Policy::Defaults();

	assert_eq!(Row.len(), 3);

	for Each in &Row {
		assert!(
			S2::Family::Policy::Validate(Path::new(""), Each).is_ok(),

			"policy `{}` validates",

			Each.Rail
		);

		assert_eq!(Each.State, "On");

		assert_eq!(Each.Cell, "1000000000000000");
	}
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
