//! # Tabular::Storage::Table::Upstream::VSCodeProtocolShape: parsed protocol shape rows

/// One protocol shape row, keyed by shape name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolShape");

use redb::TableDefinition;
