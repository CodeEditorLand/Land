//! # Tabular::Storage::Table::Knowledge::Container: Container

/// One persisted Container row: the universal Container<Subject: Kind> record.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainer");

use redb::TableDefinition;
