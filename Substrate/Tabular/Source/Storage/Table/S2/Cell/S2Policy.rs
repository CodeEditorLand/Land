//! # Tabular::Storage::Table::S2::Cell::S2Policy: S2Policy

/// One S2 policy: a rail addressed by an S2 cell with an on/off state.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Policy");

use redb::TableDefinition;
