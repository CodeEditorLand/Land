//! # Tabular::Storage::Table::Upstream::VSCodeProtocolProxyOrder: protocol proxy order rows

/// One protocol proxy order row, keyed by index and name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolProxyOrder");

use redb::TableDefinition;
