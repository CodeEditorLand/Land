//! # Tabular::Storage::Table::Derived::ConfigurationModel: configuration model rows

/// One configuration model row, keyed by configuration setting identity.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedConfigurationModel");

use redb::TableDefinition;
