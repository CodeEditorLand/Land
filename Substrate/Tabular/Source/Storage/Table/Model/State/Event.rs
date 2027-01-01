//! # Tabular::Storage::Table::Model::State::Event: Event

/// One VSCode `onDid*` event: service, name, signature, module, line.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Event");

use redb::TableDefinition;
