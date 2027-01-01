//! # Tabular::Storage::Table::Upstream::VSCodeProtocolInventory: protocol inventory rows

/// One protocol inventory row, keyed by metadata key.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProtocolInventory");

use redb::TableDefinition;
