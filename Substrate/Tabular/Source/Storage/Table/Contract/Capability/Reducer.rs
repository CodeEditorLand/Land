//! # Tabular::Storage::Table::Contract::Capability::Reducer: Reducer

use redb::TableDefinition;

/// One registered reducer: id, element, kind, reads, writes.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reducer");
