//! # Tabular::Storage::Table::Upstream::VSCodeSchemaAPI: language-feature schema API rows

/// One schema API row, keyed by declaration index.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeSchemaAPI");

use redb::TableDefinition;
