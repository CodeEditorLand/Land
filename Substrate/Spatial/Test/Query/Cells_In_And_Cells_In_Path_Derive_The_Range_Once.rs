//! # Spatial::Test::Query::Cells_In_And_Cells_In_Path_Derive_The_Range_Once

#[test]
fn Fn() {
	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let (Expected_Min, Expected_Max) = Range(Declaration);

	assert_eq!(
		Cells_In(
			|Min, Max| {
				assert_eq!(
					(Min, Max),
					(Expected_Min.as_str(), Expected_Max.as_str())
				);

				Ok(vec![1u8, 2, 3])
			},
			Declaration,
		)
		.expect("reader succeeds"),
		vec![1u8, 2, 3]
	);

	assert_eq!(
		Cells_In::<Vec<u8>>(|_, _| Err(String::from("read failed")), Module)
			.expect_err("reader error propagates"),
		"read failed"
	);

	let (Expected_Min, Expected_Max) = Range(Declaration);

	assert_eq!(
		Cells_In_Path(
			|Min, Max| {
				assert_eq!(
					(Min, Max),
					(Expected_Min.as_str(), Expected_Max.as_str())
				);

				Ok(vec!["row"])
			},
			&["src/statusbar.ts", "IStatusbar"],
		)
		.expect("path reader succeeds"),
		vec!["row"]
	);

	let Too_Deep = vec!["p"; 8];

	let Why = Cells_In_Path::<Vec<u8>>(
		|_, _| Err(String::from("reader must not run")),
		&Too_Deep,
	)
	.expect_err("too deep refused before reading");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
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
