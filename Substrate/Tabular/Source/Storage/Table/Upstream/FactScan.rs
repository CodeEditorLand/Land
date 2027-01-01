//! # Tabular::Storage::Table::Upstream::FactScan: fact-pass scan coverage rows

/// One fact scan row, keyed by metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamFactScan");

use redb::TableDefinition;
