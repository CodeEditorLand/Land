//! # Tabular::Storage::Table::Host::Surface::Export: Export

use redb::TableDefinition;

/// One Element-agnostic export declaration.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Export");
