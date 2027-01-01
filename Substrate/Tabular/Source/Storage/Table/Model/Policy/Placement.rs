//! # Tabular::Storage::Table::Model::Policy::Placement: Placement

/// One build-time placement a reducer applies.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Placement");

use redb::TableDefinition;
