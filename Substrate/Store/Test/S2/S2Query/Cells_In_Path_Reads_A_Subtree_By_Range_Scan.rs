//! # LibraryStore::Test::S2Query::Cells_In_Path_Reads_A_Subtree_By_Range_Scan: Cells In Path Reads A Subtree By Range Scan
//!
//! ## Contract
//!
//! - `Fn` pins the `Cells_In_Path_Reads_A_Subtree_By_Range_Scan` case as
//!   authored.

#[test]
fn Fn() {
	let Row = |ID: u64| {
		let mut Each = LibraryStore::Inventory::S2::Family::Cell::Type {
			Cell: Spatial::Cell::Address::Key::Fn(ID),

			Digest: String::new(),

			Face: Spatial::Cell::Address::Face::Fn(ID),

			Family: String::from("S2Shape"),

			Kind: String::from("Shape"),

			Level: Spatial::Cell::Address::Level::Fn(ID),

			Parent: Spatial::Cell::Tree::Parent::Fn(ID)
				.map(Spatial::Cell::Address::Key::Fn)
				.unwrap_or_default(),

			Ref: String::from("test"),

			Token: Spatial::Cell::Address::Token::Fn(ID),
		};

		Each.Digest =
			LibraryStore::Inventory::S2::Family::Cell::Digest_For::Fn(&Each);

		Each
	};

	let Module =
		Spatial::Cell::Embed::Cell_Of_Path::Fn(&["src/statusbar.ts"]).unwrap();

	let Declaration = Spatial::Cell::Embed::Cell_Of_Path::Fn(&[
		"src/statusbar.ts",
		"IStatusbar",
	])
	.unwrap();

	let Other =
		Spatial::Cell::Embed::Cell_Of_Path::Fn(&["src/other.ts"]).unwrap();

	let At = Scratch("s2-query");

	LibraryStore::Inventory::S2::Family::Cell::Write(
		&At,
		&[Row(Module), Row(Declaration), Row(Other)],
	)
	.unwrap();

	let Inside =
		S2::Address::Query::Cells_In_Path::Fn(&At, &["src/statusbar.ts"])
			.expect("the range scan reads the subtree");

	assert_eq!(
		Inside.len(),
		2,
		"the module cell and its declaration: {:?}",
		Inside.iter().map(|Each| &Each.Cell).collect::<Vec<_>>()
	);

	assert!(
		Inside.iter().all(|Each| {
			Each.Cell != Spatial::Cell::Address::Key::Fn(Other)
		})
	);

	let One = S2::Address::Query::Cells_In_Path::Fn(
		&At,
		&["src/statusbar.ts", "IStatusbar"],
	)
	.unwrap();

	assert_eq!(One.len(), 1);

	assert_eq!(One[0].Cell, Spatial::Cell::Address::Key::Fn(Declaration));

	let _ = std::fs::remove_file(&At);
}

use LibraryStore::{Contract::Schema, Inventory::S2};

use crate::Support::Shared::Scratch::Fn as Scratch;
