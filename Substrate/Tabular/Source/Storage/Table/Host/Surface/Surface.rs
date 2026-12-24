//! # Tabular::Storage::Table::Host::Surface::Surface: Surface

use redb::TableDefinition;

/// One inventory surface: plane, mechanism, key, provider, source, status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Surface");
