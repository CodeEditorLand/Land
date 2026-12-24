//! # Tabular::Storage::Table::Contract::Fact::Mined: Mined

use redb::TableDefinition;

/// One unclaimed AST motif the scan counted.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Mined");
