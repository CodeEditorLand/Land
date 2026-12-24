//! # Tabular::Storage::Table::Contract::Capability::Tree: Tree

use redb::TableDefinition;

/// One source tree a capability owns: prefixes, element and fact counts.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tree");
