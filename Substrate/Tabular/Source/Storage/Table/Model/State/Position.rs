//! # Tabular::Storage::Table::Model::State::Position: Position

/// One position row: family, discovered, modelled, generated, implemented, gap.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Position");

use redb::TableDefinition;
