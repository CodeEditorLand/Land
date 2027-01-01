//! # Tabular::Storage::Table::Upstream::ContributionConfigurationKey: source-declared configuration key rows

/// One source-declared configuration key row, keyed by key, module and line.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionConfigurationKey");

use redb::TableDefinition;
