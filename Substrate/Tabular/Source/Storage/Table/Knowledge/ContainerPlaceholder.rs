//! # Tabular::Storage::Table::Knowledge::ContainerPlaceholder: ContainerPlaceholder

/// One persisted ContainerPlaceholder row: a typed Placeholder hole for an
/// expected unresolved Entity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerPlaceholder");

use redb::TableDefinition;
