//! # Tabular::Storage::Table::Knowledge::ContainerDelivery: ContainerDelivery

/// One persisted ContainerDelivery row: the NoticeChannelDelivery projection of
/// a Channel.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerDelivery");

use redb::TableDefinition;
