//! # Tabular::Storage::Table::Contract::Capability::Adapter: Adapter

/// How one Element is derived, gated, measured and applied.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Adapter");

use redb::TableDefinition;
