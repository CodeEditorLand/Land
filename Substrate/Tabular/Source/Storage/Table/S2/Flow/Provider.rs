//! # Tabular::Storage::Table::S2::Flow::Provider: Provider

/// One surface provider: plane, channel, method, kind, handler and state.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Provider");

use redb::TableDefinition;
