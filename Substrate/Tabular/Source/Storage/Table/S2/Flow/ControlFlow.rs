//! # Tabular::Storage::Table::S2::Flow::ControlFlow: ControlFlow

/// One control-flow template: kind, steps, ports, args, site.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ControlFlow");

use redb::TableDefinition;
