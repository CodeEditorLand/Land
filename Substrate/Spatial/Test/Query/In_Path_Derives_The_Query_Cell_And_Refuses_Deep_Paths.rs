//! # Spatial::Test::Query::In_Path_Derives_The_Query_Cell_And_Refuses_Deep_Paths

use Spatial::{
	Cell::{
		Address::Key::Fn as Key,
		Embed::Cell_Of_Path::Fn as Cell_Of_Path,
		Tree::Range::Fn as Range,
	},
	Query::Filter::{
		Cells_In::Fn as Cells_In,
		Cells_In_Path::Fn as Cells_In_Path,
		In::Fn as In,
		In_Path::Fn as In_Path,
		Linked_In::Fn as Linked_In,
		Lookup::Fn as Lookup,
	},
};

use crate::Support::PathItem::Struct as Path_Item;
use crate::Support::LinkItem::Struct as Link_Item;
use crate::Support::KeyedItem::Struct as Keyed_Item;
use crate::Support::Row::Fn as Row;
use crate::Support::Link::Fn as Link;
use crate::Support::Keyed::Fn as Keyed;
use crate::Support::IDs::Fn as IDs;

#[test]
fn Fn() {
	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Rows = vec![
		Row("module", &Key(Module)),
		Row("declaration", &Key(Declaration)),
		Row("deep", &format!("{}>{}", Key(Module), Key(Declaration))),
	];

	assert_eq!(
		IDs(&In_Path(&Rows, &["src/statusbar.ts"]).expect("path maps")),
		vec!["module", "declaration", "deep"]
	);

	assert_eq!(
		IDs(&In_Path(&Rows, &["src/statusbar.ts", "IStatusbar"])
			.expect("path maps")),
		vec!["declaration", "deep"]
	);

	let Too_Deep = vec!["p"; 8];

	let Why = In_Path(&Rows, &Too_Deep).expect_err("too deep refused");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
}
