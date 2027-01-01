//! # Tabular::Storage::Table::Upstream::ContributionMeta: contribution fact coverage metadata row

/// The contribution fact coverage row, keyed by the fixed `Contribution` key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionMeta");

use redb::TableDefinition;
