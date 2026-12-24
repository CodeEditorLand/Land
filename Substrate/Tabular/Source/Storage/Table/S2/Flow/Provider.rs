//! # Tabular::Storage::Table::S2::Flow::Provider: Provider

use redb::TableDefinition;

/// One surface provider: plane, channel, method, kind, handler and state.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Provider");
