//! # Tabular::Storage::Table::Contract::Fact::Manifest: Manifest

use redb::TableDefinition;

/// A composition's expected compile manifest: included items and forbidden
/// tokens.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Manifest");
