//! # Tabular::Storage::Table::Upstream::VSCodeSchemaMeta: language-feature schema metadata rows

/// One schema metadata row, keyed by metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeSchemaMeta");

use redb::TableDefinition;
