//! # Tabular::Storage::Table::Upstream::VSCodeSchemaInterface: language-feature schema interface rows

/// One schema interface row, keyed by interface name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeSchemaInterface");

use redb::TableDefinition;
