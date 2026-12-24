//! # Tabular::Storage::Table::S2::Flow::Transition: Transition

use redb::TableDefinition;

/// One provider state machine edge: surface, from, event, to, guard.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Transition");
