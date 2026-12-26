//! # LibraryStore::Test::S2Stores::The_Default_S2_Rows_Validate: The Default S2 Rows Validate
//!
//! ## Contract
//!
//! - `Fn` pins the `The_Default_S2_Rows_Validate` case as authored.

#[test]
fn Fn() {

	for Each in &S2::Family::Shape::Defaults() {
		assert!(
			S2::Family::Shape::Validate(Path::new(""), Each).is_ok(),

			"shape `{}` validates",

			Each.ID
		);
	}

	for Each in &S2::Family::Invocation::Defaults() {
		assert!(S2::Family::Invocation::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Family::Sequence::Defaults() {
		assert!(S2::Family::Sequence::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Family::Flow::Defaults() {
		assert!(S2::Family::Flow::Validate(Path::new(""), Each).is_ok());
	}

	for Each in &S2::Family::Link::Defaults() {
		assert!(S2::Family::Link::Validate(Path::new(""), Each).is_ok());
	}
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
