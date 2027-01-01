//! # Tabular::Storage::Table::Upstream::VSCodeProtocolChannel: parsed protocol channel rows

/// One protocol channel row, keyed by channel name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolChannel");

use redb::TableDefinition;
