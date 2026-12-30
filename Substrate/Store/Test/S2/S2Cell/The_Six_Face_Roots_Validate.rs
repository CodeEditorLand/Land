//! # LibraryStore::Test::S2Cell::The_Six_Face_Roots_Validate: The Six Face Roots Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Six_Face_Roots_Validate` case as authored.

#[test]
fn Fn() {

	let Row = S2::Family::Cell::Defaults();

	assert_eq!(Row.len(), 6, "one root per S2 face");

	for Each in &Row {
		assert!(
			S2::Family::Cell::Validate(Path::new(""), Each).is_ok(),

			"root `{}` validates",

			Each.Cell
		);

		assert_eq!(Each.Level, 0);

		assert!(Each.Parent.is_empty());
	}
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
