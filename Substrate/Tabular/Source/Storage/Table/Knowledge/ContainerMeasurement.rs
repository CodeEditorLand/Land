//! # Tabular::Storage::Table::Knowledge::ContainerMeasurement: ContainerMeasurement

/// One persisted ContainerMeasurement row: a Container-typed measurement with
/// closed dimension and single unit C.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerMeasurement");

use redb::TableDefinition;
