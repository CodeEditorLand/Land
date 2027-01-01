//! # Tabular::Storage::Table::Upstream::ContributionViewContainer: source-declared view container rows

/// One source-declared view container row, keyed by container id, module and
/// line.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionViewContainer");

use redb::TableDefinition;
