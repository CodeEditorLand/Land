//! # Tabular::Storage::Table::Foundation::Store::Commitlog: Commitlog

/// One committed transaction: seq, digest, write set.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Commitlog");

use redb::TableDefinition;
