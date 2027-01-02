//! # Spatial::Test::Query::Support::Link: a link support item pointing at the given target

pub fn Fn(Target: &str) -> Link_Item {
	Link_Item { Target: Target.to_string() }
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
	LinkItem::SupportLinkItem as Link_Item,
	PathItem::SupportPathItem as Path_Item,
	Row::Fn as Row,
};
