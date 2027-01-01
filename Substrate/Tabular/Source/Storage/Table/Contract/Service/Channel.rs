//! # Tabular::Storage::Table::Contract::Service::Channel: Channel

/// An IPC channel: the id a `registerChannel('...', ...)` names and the handler
/// it registers.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Channel");

use redb::TableDefinition;
