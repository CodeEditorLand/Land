//! # Tabular::Storage::Table::Contract::Command::Change: Change

/// One landed edit to Land source: path, digests, what the owner requested,
/// gate, verdict.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Change");

use redb::TableDefinition;
