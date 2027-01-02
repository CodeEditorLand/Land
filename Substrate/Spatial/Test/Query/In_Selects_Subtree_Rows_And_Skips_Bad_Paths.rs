//! # Spatial::Test::Query::In_Selects_Subtree_Rows_And_Skips_Bad_Paths: in selects subtree rows and skips bad paths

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

use crate::Support::{
	IDs::Fn as IDs,
	Keyed::Fn as Keyed,
	KeyedItem::SupportKeyedItem as Keyed_Item,
	Link::Fn as Link,
	LinkItem::SupportLinkItem as Link_Item,
	PathItem::SupportPathItem as Path_Item,
	Row::Fn as Row,
};
