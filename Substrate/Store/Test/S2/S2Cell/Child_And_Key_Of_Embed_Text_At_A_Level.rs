//! # LibraryStore::Test::S2Cell::Child_And_Key_Of_Embed_Text_At_A_Level: Child And Key Of Embed Text At A Level
//!
//! ## Contract
//!
//! - `Fn` pins the `Child_And_Key_Of_Embed_Text_At_A_Level` case as authored.

#[test]
fn Fn() {

	let Root = 1u64 << 60;

	let Child =
		Spatial::Cell::Tree::Child::Fn(Root, 1).expect("root has children");

	assert_eq!(Spatial::Cell::Address::Level::Fn(Child), 1);

	assert_eq!(Spatial::Cell::Tree::Parent::Fn(Child), Some(Root));

	assert!(
		Spatial::Cell::Tree::Child::Fn(Root, 4).is_err(),

		"index 4 is not a child"
	);

	let Key = Spatial::Cell::Embed::Key_Of::Fn("RendererMain", 1);

	assert_eq!(Key.len(), 16);

	assert_eq!(
		Key,

		Spatial::Cell::Embed::Key_Of::Fn("RendererMain", 1),

		"the embedding is deterministic"
	);

	let ID = Spatial::Cell::Address::Parse_Key::Fn(&Key).expect("key parses");

	assert_eq!(Spatial::Cell::Address::Level::Fn(ID), 1);

	assert_eq!(Spatial::Cell::Address::Face::Fn(ID), 0);

	let Deeper = Spatial::Cell::Embed::Key_Of::Fn("RendererMain", 4);

	assert_eq!(
		Spatial::Cell::Address::Level::Fn(
			Spatial::Cell::Address::Parse_Key::Fn(&Deeper).unwrap()
		),

		4
	);

	assert_ne!(Key, Deeper);

	let mut Each = S2::Family::Cell::Defaults().remove(0);

	Each.Cell = Key;

	Each.Parent = Spatial::Cell::Address::Key::Fn(Root);

	Each.Level = 1;

	Each.Token = Spatial::Cell::Address::Token::Fn(ID);

	Each.Digest = S2::Family::Cell::Digest_For::Fn(&Each);

	assert!(S2::Family::Cell::Validate(Path::new(""), &Each).is_ok());
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
