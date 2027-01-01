//! # Tabular::Storage::Table::Structure::Flow::Subscription: Subscription

/// One subscriber to one rail: id, rail, consumer, detail.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Subscription");

use redb::TableDefinition;
