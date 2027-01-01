//! # Tabular::Storage::Table::Derived::CrossLanguage: cross-language contract rows

/// One cross-language contract row, keyed by contract identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedCrossLanguage");

use redb::TableDefinition;
