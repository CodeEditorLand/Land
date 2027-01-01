//! # LibraryStore::Inventory::S2::Address::Query::ImplPath_Row_Shape: the path row adapter for Shape

impl Spatial::Query::Row::Path_Row::RowPath_Row for S2::Family::Shape::Type {

	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
}

use crate::Inventory::S2;
