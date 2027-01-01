//! # Tabular::Storage::Table::Upstream::ContributionLanguage: built-in extension language rows

/// One built-in extension language declaration row, keyed by
/// `<ExtensionID>/<Language>`.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionLanguage");

use redb::TableDefinition;
