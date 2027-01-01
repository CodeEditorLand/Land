//! # Tabular::Storage::Table::S2::Cell::S2Cell: S2Cell

/// One S2 cell address: key, parent, level, face, token, kind, family, ref.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Cell");

use redb::TableDefinition;
