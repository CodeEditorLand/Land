//! # Spatial::Test::Query::Linked_In_Follows_Target_Paths

#[test]
fn Fn() {
	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Other = Cell_Of_Path(&["src/other.ts"]).expect("other cell");

	let Module_Key = Key(Module);

	let Declaration_Key = Key(Declaration);

	let Targets = vec![
		Row("module", &Module_Key),
		Row("declaration", &Declaration_Key),
		Row("deep", &format!("{Module_Key}>{Declaration_Key}")),
		Row("other", &Key(Other)),
		Row("bad", "zz"),
		Row("empty", ""),
	];

	let Links = vec![
		Link("module"),
		Link("declaration"),
		Link("deep"),
		Link("other"),
		Link("bad"),
		Link("empty"),
		Link("missing"),
	];

	let All = Linked_In(&Links, &Targets, Module);

	assert_eq!(All.len(), 3);

	assert_eq!(
		All.iter().map(|Each| Each.Target.as_str()).collect::<Vec<_>>(),
		vec!["module", "declaration", "deep"]
	);

	assert_eq!(
		Linked_In(&Links, &Targets, Declaration)
			.iter()
			.map(|Each| Each.Target.as_str())
			.collect::<Vec<_>>(),
		vec!["declaration", "deep"]
	);

	let Other_Links = Linked_In(&Links, &Targets, Other);

	assert_eq!(Other_Links.len(), 1);

	assert_eq!(Other_Links[0].Target, "other");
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
