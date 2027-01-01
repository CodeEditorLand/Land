//! # Tabular::Storage::Table::Contract::Command::Command: Command

/// A registered command: id, module, line, digest, side.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Command");

use redb::TableDefinition;
