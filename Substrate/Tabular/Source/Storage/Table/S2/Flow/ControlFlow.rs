//! # Tabular::Storage::Table::S2::Flow::ControlFlow: ControlFlow

use redb::TableDefinition;

/// One control-flow template: kind, steps, ports, args, site.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ControlFlow");
