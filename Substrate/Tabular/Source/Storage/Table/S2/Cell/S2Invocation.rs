//! # Tabular::Storage::Table::S2::Cell::S2Invocation: S2Invocation

/// One S2 invocation: shape, site, args, result, sequence and order.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Invocation");

use redb::TableDefinition;
