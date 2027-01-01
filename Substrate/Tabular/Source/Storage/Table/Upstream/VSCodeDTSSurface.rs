//! # Tabular::Storage::Table::Upstream::VSCodeDTSSurface: vscode.d.ts namespace surface pair rows

/// One vscode.d.ts surface pair row, keyed by source index.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeDTSSurface");

use redb::TableDefinition;
