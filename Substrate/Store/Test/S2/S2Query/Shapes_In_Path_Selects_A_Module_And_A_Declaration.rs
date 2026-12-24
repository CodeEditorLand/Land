//! # LibraryStore::Test::S2Query::Shapes_In_Path_Selects_A_Module_And_A_Declaration: Shapes In Path Selects A Module And A Declaration
//!
//! ## Contract
//!
//! - `Fn` pins the `Shapes_In_Path_Selects_A_Module_And_A_Declaration` case as authored.

#[test]
fn Fn() {
	let Schemas = vec![
		Decl("src/statusbar.ts", "IStatusbar"),
		Decl("src/statusbar.ts", "EntryKind"),
		Decl("src/other.ts", "IOther"),
	];

	let Shapes = LibraryStore::Inventory::Join::Shapes_From_Schemas::Fn(&Schemas);

	let Module = S2::Address::Query::Shapes_In_Path::Fn(&Shapes, &["src/statusbar.ts"])
		.expect("the module path fits");

	assert_eq!(
		Module.len(),
		2,
		"both statusbar declarations: {:?}",
		Module.iter().map(|Each| &Each.Name).collect::<Vec<_>>()
	);

	let One =
		S2::Address::Query::Shapes_In_Path::Fn(&Shapes, &["src/statusbar.ts", "IStatusbar"])
			.expect("the declaration path fits");

	assert_eq!(One.len(), 1);

	assert_eq!(One[0].Name, "IStatusbar");

	let Other = S2::Address::Query::Shapes_In_Path::Fn(&Shapes, &["src/other.ts"]).unwrap();

	assert_eq!(Other.len(), 1);

	assert_eq!(Other[0].Name, "IOther");

	let Missing =
		S2::Address::Query::Shapes_In_Path::Fn(&Shapes, &["src/absent.ts"]).unwrap();

	assert!(Missing.is_empty());
}

use LibraryStore::Inventory::S2;
use LibraryStore::Contract::Schema;
use crate::Support::Shared::Scratch::Fn as Scratch;
use crate::Support::Inventory::S2Query::Decl::Fn as Decl;
