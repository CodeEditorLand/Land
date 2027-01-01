//! # Tabular::Storage::Table::Model::Boundary::Boundary: Boundary

/// One IPC boundary per service: channels, proxies, schemas, hole count.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Boundary");

use redb::TableDefinition;
