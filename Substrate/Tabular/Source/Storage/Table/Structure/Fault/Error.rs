//! # Tabular::Storage::Table::Structure::Fault::Error: Error

/// One boundary error contract: id, boundary, kind, code, when, recovery, gate.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Error");

use redb::TableDefinition;
