//! # Tabular::Storage::Table::Model::Boundary::Hook: Hook

/// A reducer attached to a table write: module, table, phase, event, reducer.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Hook");

use redb::TableDefinition;
