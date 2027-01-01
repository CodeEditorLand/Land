//! # Tabular::Storage::Table::S2::Cell::S2Flow: S2Flow

/// One S2 flow: element, path, sequence steps, inputs, outputs, reducer,
/// checks.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Flow");

use redb::TableDefinition;
