//! # Tabular::Storage::Table::Structure::Flow::Touch: Touch

/// One reducer touch: rail, by, event, state, seq.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Touch");

use redb::TableDefinition;
