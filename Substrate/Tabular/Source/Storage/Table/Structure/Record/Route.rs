//! # Tabular::Storage::Table::Structure::Record::Route: Route

/// A route: channel, command, provider binding and policy.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Route");

use redb::TableDefinition;
