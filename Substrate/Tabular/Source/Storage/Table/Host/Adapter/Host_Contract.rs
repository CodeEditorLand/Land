//! # Tabular::Storage::Table::Host::Adapter::Host_Contract: Host_Contract

/// One host contract: the host-neutral ports and their version.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Contract");

use redb::TableDefinition;
