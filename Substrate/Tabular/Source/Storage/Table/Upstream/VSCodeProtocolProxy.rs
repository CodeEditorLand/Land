//! # Tabular::Storage::Table::Upstream::VSCodeProtocolProxy: declared protocol proxy rows

/// One protocol proxy row, keyed by proxy id.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolProxy");

use redb::TableDefinition;
