//! # Spatial::Test::Query::Support::LinkItem::ImplLinkRow

impl Spatial::Query::Row::Link_Row::Trait for super::Struct {

	fn Target(&self) -> &str { &self.Target }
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
	KeyedItem::Struct as Keyed_Item,
	Link::Fn as Link,
	PathItem::Struct as Path_Item,
	Row::Fn as Row,
};
