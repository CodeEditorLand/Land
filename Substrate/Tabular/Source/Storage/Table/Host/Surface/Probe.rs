//! # Tabular::Storage::Table::Host::Surface::Probe: Probe

use redb::TableDefinition;

/// One telemetry point gated by a rail: template, point, tag, rail.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Probe");
