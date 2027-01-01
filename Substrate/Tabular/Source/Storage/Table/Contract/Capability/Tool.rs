//! # Tabular::Storage::Table::Contract::Capability::Tool: Tool

/// An admitted, reusable tool: digest, reads, writes, gate.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tool");

use redb::TableDefinition;
