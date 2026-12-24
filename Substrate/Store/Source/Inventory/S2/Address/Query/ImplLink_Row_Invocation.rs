//! # LibraryStore::Inventory::S2::Address::Query::ImplLink_Row_Invocation: the link row adapter for Invocation

use crate::Inventory::S2;

impl Spatial::Query::Row::Link_Row::Trait for S2::Family::Invocation::Type {
	fn Target(&self) -> &str { &self.Sequence }
}
