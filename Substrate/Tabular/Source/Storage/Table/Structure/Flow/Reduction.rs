//! # Tabular::Storage::Table::Structure::Flow::Reduction: Reduction

/// One reduction event: reducer, seq, output digest, touches.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reduction");

use redb::TableDefinition;
