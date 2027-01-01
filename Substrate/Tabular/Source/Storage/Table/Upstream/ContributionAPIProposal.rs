//! # Tabular::Storage::Table::Upstream::ContributionAPIProposal: upstream API proposal rows

/// One upstream API proposal row, keyed by proposal id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionAPIProposal");

use redb::TableDefinition;
