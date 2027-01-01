//! # Tabular::Storage::Table::Upstream::VSCodeSchemaType: language-feature schema type rows

/// One schema type row, keyed by declaration index.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeSchemaType");

use redb::TableDefinition;
