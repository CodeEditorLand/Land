//! # Tabular::Storage::Table::Knowledge::ContainerRoute: ContainerRoute

/// One persisted ContainerRoute row: the NoticeChannelRoute projection of a
/// Channel.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerRoute");

use redb::TableDefinition;
