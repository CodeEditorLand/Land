//! # Tabular::Storage::Table::Upstream::FactSnapshot: fact-pass commit snapshot rows

/// One fact snapshot row, keyed by metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamFactSnapshot");

use redb::TableDefinition;
