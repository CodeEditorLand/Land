//! # Spatial::Test::Query::Support::Row: a path support item with the given id and path

pub fn Fn(ID: &str, Path: &str) -> Path_Item {
	Path_Item { ID: ID.to_string(), Path: Path.to_string() }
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
};
