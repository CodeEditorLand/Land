//! # Tabular::Storage::Table::Upstream::VSCodeProcessModel: VS Code/Land process-model fact rows
//!
//! ## Contract
//! - `Const` holds one typed process-model fact row keyed by source index; read
//!   by `Store::Upstream::VSCodeProcessModel`.

/// One process-model fact row, keyed by source index.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamVSCodeProcessModel");

use redb::TableDefinition;
