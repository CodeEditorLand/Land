//! # Spatial::Test::Query::Support::PathItem::ImplPathRow: path-row access for the support item: its id and path

impl Spatial::Query::Row::Path_Row::RowPath_Row for super::SupportPathItem {
	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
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
	Row::Fn as Row,
};
