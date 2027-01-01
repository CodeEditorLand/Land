//! # Tabular::Storage::Table::Host::Adapter::Host_Override: Host_Override

/// One host override: a per-port overload of a provider binding.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Override");

use redb::TableDefinition;
