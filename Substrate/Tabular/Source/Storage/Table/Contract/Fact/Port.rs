//! # Tabular::Storage::Table::Contract::Fact::Port: Port

/// The lifecycle port of an operating procedure: hooks, contract, machine.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Port");

use redb::TableDefinition;
