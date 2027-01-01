//! # Tabular::Storage::Table::Upstream::VSCodeAPI: declared vscode.d.ts API signature rows

/// One API signature row, keyed by row id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeAPI");

use redb::TableDefinition;
