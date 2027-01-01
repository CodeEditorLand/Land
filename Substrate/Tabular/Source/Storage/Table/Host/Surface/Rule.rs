//! # Tabular::Storage::Table::Host::Surface::Rule: Rule

/// One rail rule: target rail derived from input rails by kind.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Rule");

use redb::TableDefinition;
