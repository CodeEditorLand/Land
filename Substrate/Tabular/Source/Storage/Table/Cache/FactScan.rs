//! # Tabular::Storage::Table::Cache::FactScan: per-file fact-scan cache records

/// One content-addressed fact-scan cache record, keyed by its record key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("CacheFactScan");

use redb::TableDefinition;
