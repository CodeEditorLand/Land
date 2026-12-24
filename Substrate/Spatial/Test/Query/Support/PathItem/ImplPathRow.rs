//! # Spatial::Test::Query::Support::PathItem::ImplPathRow

impl Spatial::Query::Row::Path_Row::Trait for super::Struct {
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

use crate::Support::LinkItem::Struct as Link_Item;
use crate::Support::KeyedItem::Struct as Keyed_Item;
use crate::Support::Row::Fn as Row;
use crate::Support::Link::Fn as Link;
use crate::Support::Keyed::Fn as Keyed;
use crate::Support::IDs::Fn as IDs;
