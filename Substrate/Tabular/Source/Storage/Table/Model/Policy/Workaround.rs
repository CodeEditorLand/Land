//! # Tabular::Storage::Table::Model::Policy::Workaround: Workaround

/// One declared workaround with its cause, regime and retirement.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Workaround");

use redb::TableDefinition;
