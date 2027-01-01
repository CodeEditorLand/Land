//! # Tabular::Storage::Table::Model::State::StateFamily: StateFamily

/// One VSCode state enum: name, module, line, members.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("StateFamily");

use redb::TableDefinition;
