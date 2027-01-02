//! # LibraryStore::Inventory::S2::Address::Query::Cells_In: the `S2Cell` rows whose cell lies inside `Cell`, read by one redb range scan over the cell-keyed table (`S2::Family::Cell::Range`)

/// The `S2Cell` rows whose cell lies inside `Cell`, read by one redb range
/// scan over the cell-keyed table (`S2::Family::Cell::Range`).
pub fn Fn(
	Store: &std::path::Path,

	Cell: u64,
) -> Result<Vec<crate::Inventory::S2::Family::Cell::Type>, String> {
	Spatial::Query::Filter::Cells_In::Fn(
		|Min, Max| {
			crate::Foundation::Family::Read_Range::Fn::<
				crate::Inventory::S2::Family::Cell::Type,
			>(
				Store, Tabular::Storage::Table::S2::Cell::S2Cell::Const, Min, Max
			)
		},
		Cell,
	)
}

use crate::Inventory::S2;
