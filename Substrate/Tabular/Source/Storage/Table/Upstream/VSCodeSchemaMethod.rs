//! # Tabular::Storage::Table::Upstream::VSCodeSchemaMethod: language-feature schema method rows

/// One schema method row, keyed by owner and name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeSchemaMethod");

use redb::TableDefinition;
