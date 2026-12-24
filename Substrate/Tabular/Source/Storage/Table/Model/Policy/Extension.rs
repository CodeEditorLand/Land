//! # Tabular::Storage::Table::Model::Policy::Extension: Extension

use redb::TableDefinition;

/// One built-in extension the pinned upstream editor declares.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Extension");
