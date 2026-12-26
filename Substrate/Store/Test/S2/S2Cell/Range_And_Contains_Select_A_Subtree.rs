//! # LibraryStore::Test::S2Cell::Range_And_Contains_Select_A_Subtree: Range And Contains Select A Subtree
//!
//! ## Contract
//!
//! - `Fn` pins the `Range_And_Contains_Select_A_Subtree` case as authored.

#[test]
fn Fn() {

	let Root = 1u64 << 60;

	let Child =
		Spatial::Cell::Tree::Child::Fn(Root, 2).expect("root has children");

	let Grandchild =
		Spatial::Cell::Tree::Child::Fn(Child, 1).expect("child has children");

	assert!(Spatial::Cell::Tree::Contains::Fn(Root, Child));

	assert!(Spatial::Cell::Tree::Contains::Fn(Root, Grandchild));

	assert!(Spatial::Cell::Tree::Contains::Fn(Child, Grandchild));

	assert!(!Spatial::Cell::Tree::Contains::Fn(Child, Root));

	assert!(!Spatial::Cell::Tree::Contains::Fn(
		Child,

		Spatial::Cell::Tree::Child::Fn(Root, 1).unwrap()
	));

	let (Min, Max) = Spatial::Cell::Tree::Range::Fn(Child);

	let Child_Key = Spatial::Cell::Address::Key::Fn(Child);

	let Grandchild_Key = Spatial::Cell::Address::Key::Fn(Grandchild);

	assert!(
		Min.as_str() <= Child_Key.as_str()
			&& Child_Key.as_str() <= Max.as_str()
	);

	assert!(
		Min.as_str() <= Grandchild_Key.as_str()
			&& Grandchild_Key.as_str() <= Max.as_str(),

		"a descendant is inside the range"
	);

	let (Root_Min, Root_Max) = Spatial::Cell::Tree::Range::Fn(Root);

	assert_eq!(Root_Min, "0000000000000001");

	assert_eq!(Root_Max, "1fffffffffffffff");

	let (Text_Min, Text_Max) =
		Spatial::Cell::Tree::Range_Of::Fn("RendererMain", 1);

	assert!(Text_Min <= Text_Max);

	assert!(Text_Min <= Spatial::Cell::Embed::Key_Of::Fn("RendererMain", 1));
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
