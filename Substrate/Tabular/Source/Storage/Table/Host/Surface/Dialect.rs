//! # Tabular::Storage::Table::Host::Surface::Dialect: Dialect

/// One export dialect: name, version, closed operations and digest.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Dialect");

use redb::TableDefinition;
