//! # Tabular::Storage::Table::Upstream::ContributionContextKey: source-declared context key rows

/// One source-declared context key row, keyed by context key id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionContextKey");

use redb::TableDefinition;
