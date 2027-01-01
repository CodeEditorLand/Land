//! # Tabular::Storage::Table::Upstream::ContributionWorkbenchModule: workbench module import graph rows

/// One workbench module import graph row, keyed by module path.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamContributionWorkbenchModule");

use redb::TableDefinition;
