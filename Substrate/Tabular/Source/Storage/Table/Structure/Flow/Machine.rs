//! # Tabular::Storage::Table::Structure::Flow::Machine: Machine

/// One transition of one machine: machine, from, event, to, guard.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Machine");

use redb::TableDefinition;
