//! # Tabular::Storage::Table::S2::Cell::S2Link: S2Link

/// One S2 link: a source-to-target edge between files/artifacts and shapes.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Link");

use redb::TableDefinition;
