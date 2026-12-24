//! # Tabular::Storage::Table::Model::Boundary::Boundary: Boundary

use redb::TableDefinition;

/// One IPC boundary per service: channels, proxies, schemas, hole count.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Boundary");
