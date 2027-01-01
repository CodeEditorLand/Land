//! # Tabular::Storage::Table::Model::Schema::Listener: Listener

/// One subscription listener: id, table, predicate, view.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Listener");

use redb::TableDefinition;
