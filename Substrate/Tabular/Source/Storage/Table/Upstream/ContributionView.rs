//! # Tabular::Storage::Table::Upstream::ContributionView: source-declared view rows

/// One source-declared view row, keyed by view id, module and line.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionView");

use redb::TableDefinition;
