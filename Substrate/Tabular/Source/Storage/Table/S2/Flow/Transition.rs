//! # Tabular::Storage::Table::S2::Flow::Transition: Transition

/// One provider state machine edge: surface, from, event, to, guard.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Transition");

use redb::TableDefinition;
