//! # Tabular::Storage::Table::Upstream::VSCodeProtocolAlias: parsed protocol alias rows

/// One protocol alias row, keyed by alias key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolAlias");

use redb::TableDefinition;
