//! # Tabular::Storage::Table::Structure::Fault::Need: Need

use redb::TableDefinition;

/// One tool need: tool, use wrapper, reason, gate.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Need");
