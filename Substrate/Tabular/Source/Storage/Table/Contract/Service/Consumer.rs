//! # Tabular::Storage::Table::Contract::Service::Consumer: Consumer

use redb::TableDefinition;

/// One service referrer: service row key, symbol, referrer module, context.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Consumer");
