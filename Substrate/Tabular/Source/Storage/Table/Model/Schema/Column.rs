//! # Tabular::Storage::Table::Model::Schema::Column: Column

/// One typed column of a declared type: table, name, type, default, flags,
/// position.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Column");

use redb::TableDefinition;
