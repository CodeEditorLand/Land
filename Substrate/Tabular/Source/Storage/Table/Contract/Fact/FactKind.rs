//! # Tabular::Storage::Table::Contract::Fact::FactKind: FactKind

use redb::TableDefinition;

/// One fact family as a declaration: node, callee, arg, fields, key.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("FactKind");
