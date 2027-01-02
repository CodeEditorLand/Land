//! # Spatial::Test::Query::Support::KeyedItem::ImplKeyedRow: keyed-row access for the support item: key and value

impl Spatial::Query::Row::Keyed_Row::RowKeyed_Row for super::SupportKeyedItem {
	fn Key(&self) -> &str { &self.Key }

	fn Value(&self) -> &str { &self.Value }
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
	Link::Fn as Link,
	LinkItem::SupportLinkItem as Link_Item,
	PathItem::SupportPathItem as Path_Item,
	Row::Fn as Row,
};
