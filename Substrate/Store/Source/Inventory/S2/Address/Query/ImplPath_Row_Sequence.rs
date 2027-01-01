//! # LibraryStore::Inventory::S2::Address::Query::ImplPath_Row_Sequence: the path row adapter for Sequence

impl Spatial::Query::Row::Path_Row::RowPath_Row for S2::Family::Sequence::Type {

	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }
}

use crate::Inventory::S2;
