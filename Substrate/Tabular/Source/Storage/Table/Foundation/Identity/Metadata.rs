//! # Tabular::Storage::Table::Foundation::Identity::Metadata: Metadata

/// The database's own identity: schema, scope, derivation and projection.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Metadata");

use redb::TableDefinition;
