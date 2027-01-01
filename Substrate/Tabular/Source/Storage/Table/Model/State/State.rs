//! # Tabular::Storage::Table::Model::State::State: State

/// One state instance: family, id, version, content digest, flags.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("State");

use redb::TableDefinition;
