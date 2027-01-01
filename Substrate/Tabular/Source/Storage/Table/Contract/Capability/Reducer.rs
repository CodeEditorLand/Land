//! # Tabular::Storage::Table::Contract::Capability::Reducer: Reducer

/// One registered reducer: id, element, kind, reads, writes.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reducer");

use redb::TableDefinition;
