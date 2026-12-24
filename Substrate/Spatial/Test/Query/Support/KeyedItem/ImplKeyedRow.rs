//! # Spatial::Test::Query::Support::KeyedItem::ImplKeyedRow

impl Spatial::Query::Row::Keyed_Row::Trait for super::Struct {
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

use crate::Support::PathItem::Struct as Path_Item;
use crate::Support::LinkItem::Struct as Link_Item;
use crate::Support::Row::Fn as Row;
use crate::Support::Link::Fn as Link;
use crate::Support::Keyed::Fn as Keyed;
use crate::Support::IDs::Fn as IDs;
