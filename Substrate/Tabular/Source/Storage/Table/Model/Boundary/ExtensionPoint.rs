//! # Tabular::Storage::Table::Model::Boundary::ExtensionPoint: ExtensionPoint

use redb::TableDefinition;

/// One declared extension point.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ExtensionPoint");
