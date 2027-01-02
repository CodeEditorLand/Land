//! # LibraryStore::Inventory::S2::Family::Policy::ImplTrait_Type: impl keyed row

impl Spatial::Query::Row::Keyed_Row::RowKeyed_Row for Type {
	fn Key(&self) -> &str { &self.Rail }

	fn Value(&self) -> &str { &self.State }
}

use super::*;
