//! # Tabular::Storage::Table::Knowledge::ContainerChannel: ContainerChannel

/// One persisted ContainerChannel row: the core Channel transport model.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerChannel");

use redb::TableDefinition;
