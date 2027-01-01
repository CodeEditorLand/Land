//! # Tabular::Storage::Table::Structure::Flow::Constraint: Constraint

/// The constraints a composition must satisfy: id, host, required and forbidden
/// capability ids.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Constraint");

use redb::TableDefinition;
