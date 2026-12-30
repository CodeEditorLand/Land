//! # LibraryStore::Test::S2Cell::Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell: Cell Of Path Makes A Prefix The Ancestor Cell
//!
//! ## Contract
//!
//! - `Fn` pins the `Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell` case as
//!   authored.

#[test]
fn Fn() {

	let Module = Spatial::Cell::Embed::Cell_Of_Path::Fn(&["src/statusbar.ts"])
		.expect("one part fits");

	let Declaration = Spatial::Cell::Embed::Cell_Of_Path::Fn(&[
		"src/statusbar.ts",

		"IStatusbar",
	])
	.expect("two parts fit");

	assert!(Spatial::Cell::Tree::Contains::Fn(Module, Declaration));

	assert_eq!(
		Spatial::Cell::Address::Level::Fn(Module),

		Spatial::Cell::Embed::Part_Levels::Const
	);

	assert_eq!(
		Spatial::Cell::Address::Level::Fn(Declaration),

		Spatial::Cell::Embed::Part_Levels::Const * 2
	);

	assert_eq!(
		Spatial::Cell::Embed::Key_Of_Path::Fn(&[
			"src/statusbar.ts",

			"IStatusbar"
		])
		.unwrap(),

		Spatial::Cell::Address::Key::Fn(Declaration)
	);

	assert!(
		Spatial::Cell::Embed::Cell_Of_Path::Fn(&vec!["p"; 8]).is_err(),

		"8 parts * 4 levels exceeds 30"
	);
}

use std::path::Path;

use LibraryStore::Inventory::S2;

use crate::Support::Shared::Scratch::Fn as Scratch;
