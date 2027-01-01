//! # Tabular::Storage::Table::Upstream::VSCodeType: declared vscode.d.ts type rows

/// One declared type row, keyed by type id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeType");

use redb::TableDefinition;
