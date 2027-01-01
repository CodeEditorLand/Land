//! # Tabular::Storage::Table::Structure::Record::Operation: Operation

/// An operation: invocation, parameters and result.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Operation");

use redb::TableDefinition;
