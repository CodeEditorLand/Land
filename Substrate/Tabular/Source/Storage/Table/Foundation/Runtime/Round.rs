//! # Tabular::Storage::Table::Foundation::Runtime::Round: Round

/// One round of the loop: round, input digest, state hash, settled.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Round");

use redb::TableDefinition;
