//! # Tabular::Storage::Table::Upstream::LifecyclePhase: VS Code lifecycle phase rows

/// One lifecycle phase row, keyed by numeric value and member name.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamLifecyclePhase");

use redb::TableDefinition;
