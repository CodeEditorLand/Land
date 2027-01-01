//! # Tabular::Storage::Table::Host::Adapter::Host_Entry: Host_Entry

/// One artefact a host adapter places: source address, destination and mode.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Entry");

use redb::TableDefinition;
