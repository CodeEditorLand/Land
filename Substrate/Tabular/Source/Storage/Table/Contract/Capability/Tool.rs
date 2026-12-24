//! # Tabular::Storage::Table::Contract::Capability::Tool: Tool

use redb::TableDefinition;

/// An admitted, reusable tool: digest, reads, writes, gate.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tool");
