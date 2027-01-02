//! # LibraryStore::Inventory::S2::Address::Query::Cells_In_Path: the `S2Cell` rows inside the cell of `Parts`

/// The `S2Cell` rows inside the cell of `Parts`.
pub fn Fn(
	Store: &std::path::Path,

	Parts: &[&str],
) -> Result<Vec<crate::Inventory::S2::Family::Cell::Type>, String> {
	Spatial::Query::Filter::Cells_In_Path::Fn(
		|Min, Max| {
			crate::Foundation::Family::Read_Range::Fn::<
				crate::Inventory::S2::Family::Cell::Type,
			>(
				Store, Tabular::Storage::Table::S2::Cell::S2Cell::Const, Min, Max
			)
		},
		Parts,
	)
}

use crate::Inventory::S2;
