//! # Tabular::Storage::Table::Foundation::Identity::Metadata: Metadata

use redb::TableDefinition;

/// The database's own identity: schema, scope, derivation and projection.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Metadata");
