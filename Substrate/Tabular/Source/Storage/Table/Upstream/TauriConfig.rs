//! # Tabular::Storage::Table::Upstream::TauriConfig: Tauri configuration rows

/// One Tauri configuration entry, keyed by dotted path.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("UpstreamTauriConfig");

use redb::TableDefinition;
