//! # Tabular::Storage::Table::S2::Flow::FlowProjection: FlowProjection

/// One stored projection of a control-flow template for a selection.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("FlowProjection");

use redb::TableDefinition;
