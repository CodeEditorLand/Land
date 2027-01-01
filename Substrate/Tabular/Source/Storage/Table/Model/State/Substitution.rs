//! # Tabular::Storage::Table::Model::State::Substitution: Substitution

/// One substitution: what fills a boundary and how it was verified.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Substitution");

use redb::TableDefinition;
