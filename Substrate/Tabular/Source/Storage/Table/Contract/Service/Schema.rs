//! # Tabular::Storage::Table::Contract::Service::Schema: Schema

/// A declaration from the pinned source: interface/type/class/enum with members
/// and holes.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Schema");

use redb::TableDefinition;
