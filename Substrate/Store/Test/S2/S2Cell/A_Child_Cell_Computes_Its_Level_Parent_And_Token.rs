//! # LibraryStore::Test::S2Cell::A_Child_Cell_Computes_Its_Level_Parent_And_Token: A Child Cell Computes Its Level Parent And Token
//!
//! ## Contract
//!
//! - `Fn` pins the `A_Child_Cell_Computes_Its_Level_Parent_And_Token` case as
//!   authored.

#[test]
fn Fn() {
	let Root = (1u64 << 60) | (0u64 << 61);

	let ID = Spatial::Cell::Address::Parse_Key::Fn(
		&Spatial::Cell::Address::Key::Fn(Root - Root + 3 * (Root >> 2)),
	)
	.expect("parses");

	assert_eq!(Spatial::Cell::Address::Level::Fn(ID), 1);

	assert_eq!(Spatial::Cell::Address::Face::Fn(ID), 0);

	assert_eq!(
		Spatial::Cell::Tree::Parent::Fn(ID)
			.map(Spatial::Cell::Address::Key::Fn),
		Some(Spatial::Cell::Address::Key::Fn(Root))
	);

	assert_eq!(Spatial::Cell::Address::Token::Fn(ID), "0c");

	let mut Each = S2::Family::Cell::Type {
		Cell: Spatial::Cell::Address::Key::Fn(ID),

		Digest: String::new(),

		Face: 0,

		Family: String::from("S2Shape"),

		Kind: String::from("Shape"),

		Level: 1,

		Parent: Spatial::Cell::Address::Key::Fn(Root),

		Ref: String::from("Shape/1"),

		Token: String::from("0c"),
	};

	Each.Digest = S2::Family::Cell::Digest_For::Fn(&Each);

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_ok());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
