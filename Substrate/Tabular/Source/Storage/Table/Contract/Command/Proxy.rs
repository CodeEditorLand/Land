//! # Tabular::Storage::Table::Contract::Command::Proxy: Proxy

/// An extension-host RPC proxy: name, shape interface, module, line, digest,
/// side.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Proxy");

use redb::TableDefinition;
