//! # Tabular::Storage::Table::S2::Cell::S2Shape: S2Shape

use redb::TableDefinition;

/// One S2 shape: name, kind, region cover, path, arity, emit digest, status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Shape");
