//! # Tabular::Storage::Table::Contract::Fact::Composition: Composition

use redb::TableDefinition;

/// A build composition: id and the capabilities it provides.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Composition");
