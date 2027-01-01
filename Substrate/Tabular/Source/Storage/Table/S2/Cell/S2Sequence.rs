//! # Tabular::Storage::Table::S2::Cell::S2Sequence: S2Sequence

/// One S2 sequence: ordered path, invocation steps and region cover.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Sequence");

use redb::TableDefinition;
