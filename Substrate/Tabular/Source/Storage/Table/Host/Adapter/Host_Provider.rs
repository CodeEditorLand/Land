//! # Tabular::Storage::Table::Host::Adapter::Host_Provider: Host_Provider

/// One host provider: one host's bindings of a host contract's ports.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Provider");

use redb::TableDefinition;
