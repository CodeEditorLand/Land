//! # Tabular::Storage::Table::Upstream::VSCodeProtocolMethod: parsed protocol method signature rows

/// One protocol method row, keyed by owner kind, owner and method.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolMethod");

use redb::TableDefinition;
