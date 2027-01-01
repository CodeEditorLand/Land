//! # Tabular::Storage::Table::Upstream::ContributionExtension: built-in extension contribution rows

/// One built-in extension contribution row, keyed by extension identifier.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionExtension");

use redb::TableDefinition;
