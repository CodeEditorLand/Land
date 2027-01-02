//! # LibraryStore::Inventory::S2::Family::Policy::ImplTrait_Type: keyed-row implementation for a policy row: rail as key and state as value

impl Spatial::Query::Row::Keyed_Row::RowKeyed_Row for Type {
	fn Key(&self) -> &str { &self.Rail }

	fn Value(&self) -> &str { &self.State }
}

use super::*;
