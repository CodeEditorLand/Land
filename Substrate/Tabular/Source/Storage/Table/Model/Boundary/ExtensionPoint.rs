//! # Tabular::Storage::Table::Model::Boundary::ExtensionPoint: ExtensionPoint

/// One declared extension point.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ExtensionPoint");

use redb::TableDefinition;
