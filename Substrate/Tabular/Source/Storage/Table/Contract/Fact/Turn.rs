//! # Tabular::Storage::Table::Contract::Fact::Turn: Turn

use redb::TableDefinition;

/// One recorded Console turn.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Turn");
