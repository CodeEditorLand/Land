//! # Tabular::Storage::Table::Structure::Record::Route: Route

use redb::TableDefinition;

/// A route: channel, command, provider binding and policy.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Route");
