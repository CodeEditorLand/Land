//! # Tabular::Storage::Table::Host::Surface::Export: Export

/// One Element-agnostic export declaration.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Export");

use redb::TableDefinition;
