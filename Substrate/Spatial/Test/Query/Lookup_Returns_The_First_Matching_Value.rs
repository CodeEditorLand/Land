//! # Spatial::Test::Query::Lookup_Returns_The_First_Matching_Value: lookup returns the first matching value

#[test]
fn Fn() {
	let Rows =
		vec![Keyed("a", "first"), Keyed("a", "second"), Keyed("b", "third")];

	assert_eq!(Lookup(&Rows, "a"), Some("first"));

	assert_eq!(Lookup(&Rows, "b"), Some("third"));

	assert_eq!(Lookup(&Rows, "c"), None);

	assert_eq!(Lookup::<Keyed_Item>(&[], "a"), None);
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
