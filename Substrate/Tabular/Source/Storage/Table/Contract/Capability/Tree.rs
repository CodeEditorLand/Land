//! # Tabular::Storage::Table::Contract::Capability::Tree: Tree

/// One source tree a capability owns: prefixes, element and fact counts.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tree");

use redb::TableDefinition;
