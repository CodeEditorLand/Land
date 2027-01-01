//! # Tabular::Storage::Table::Contract::Fact::Step: Step

/// One procedure step: procedure, profile, input, digest, command, gate,
/// outcome.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Step");

use redb::TableDefinition;
