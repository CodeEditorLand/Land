//! # Tabular::Storage::Table::Upstream::VSCodeDTS: vscode.d.ts inventory count rows

/// One vscode.d.ts inventory row, keyed by metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeDTS");

use redb::TableDefinition;
