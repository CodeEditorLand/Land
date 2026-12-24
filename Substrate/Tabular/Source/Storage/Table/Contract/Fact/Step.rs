//! # Tabular::Storage::Table::Contract::Fact::Step: Step

use redb::TableDefinition;

/// One procedure step: procedure, profile, input, digest, command, gate,
/// outcome.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Step");
