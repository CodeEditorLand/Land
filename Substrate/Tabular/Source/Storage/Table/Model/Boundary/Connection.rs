//! # Tabular::Storage::Table::Model::Boundary::Connection: Connection

/// A declared reducer-to-reducer edge: id, from, to, kind, order.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Connection");

use redb::TableDefinition;
