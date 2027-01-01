//! # Tabular::Storage::Table::Model::Policy::Require: Require

/// One tool or pinned package the update pass requires.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Require");

use redb::TableDefinition;
