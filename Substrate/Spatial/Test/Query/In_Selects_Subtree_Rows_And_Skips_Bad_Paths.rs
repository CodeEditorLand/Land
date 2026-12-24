//! # Spatial::Test::Query::In_Selects_Subtree_Rows_And_Skips_Bad_Paths

#[test]
fn Fn() {
	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Other = Cell_Of_Path(&["src/other.ts"]).expect("other cell");

	let Module_Key = Key(Module);

	let Declaration_Key = Key(Declaration);

	let Rows = vec![
		Row("module", &Module_Key),
		Row("declaration", &Declaration_Key),
		Row("deep", &format!("{Module_Key}>{Declaration_Key}")),
		Row("other", &Key(Other)),
		Row("bad", "zz"),
		Row("mixed", &format!("{Module_Key}>bad")),
		Row("empty", ""),
	];

	assert_eq!(IDs(&In(&Rows, Module)), vec!["module", "declaration", "deep"]);

	assert_eq!(IDs(&In(&Rows, Declaration)), vec!["declaration", "deep"]);

	assert_eq!(IDs(&In(&Rows, Other)), vec!["other"]);

	assert!(In::<Path_Item>(&[], Module).is_empty());
}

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
