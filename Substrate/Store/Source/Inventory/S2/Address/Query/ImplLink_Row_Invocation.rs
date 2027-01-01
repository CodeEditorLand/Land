//! # LibraryStore::Inventory::S2::Address::Query::ImplLink_Row_Invocation: the link row adapter for Invocation

impl Spatial::Query::Row::Link_Row::RowLink_Row
	for S2::Family::Invocation::Type
{
	fn Target(&self) -> &str { &self.Sequence }
}

use crate::Inventory::S2;
