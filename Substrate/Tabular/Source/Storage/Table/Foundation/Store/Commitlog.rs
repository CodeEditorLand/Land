//! # Tabular::Storage::Table::Foundation::Store::Commitlog: Commitlog

use redb::TableDefinition;

/// One committed transaction: seq, digest, write set.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Commitlog");
