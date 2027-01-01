//! # Tabular::Storage::Table::Contract::Command::Condition: Condition

/// A host-condition site: kind, expression, module, line, digest, side.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Condition");

use redb::TableDefinition;
