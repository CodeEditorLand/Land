//! # Tabular::Storage::Table::Structure::Record::Operation: Operation

use redb::TableDefinition;

/// An operation: invocation, parameters and result.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Operation");
