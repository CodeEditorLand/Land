//! # Tabular::Storage::Table::Structure::Record::Obligation: Obligation

/// A compatibility or verification obligation.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Obligation");

use redb::TableDefinition;
