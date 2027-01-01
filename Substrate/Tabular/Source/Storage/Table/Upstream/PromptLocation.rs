//! # Tabular::Storage::Table::Upstream::PromptLocation: upstream prompt directory rows

/// One prompt location row, keyed by row name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamPromptLocation");

use redb::TableDefinition;
