//! # Tabular::Storage::Table::Model::Schema::Filter: Filter

/// One row-level filter: id, table, predicate.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Filter");

use redb::TableDefinition;
