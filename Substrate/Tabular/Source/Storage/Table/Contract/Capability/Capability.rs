//! # Tabular::Storage::Table::Contract::Capability::Capability: Capability

/// A capability a composition may provide: provider, compiled flag, feature,
/// tokens.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Capability");

use redb::TableDefinition;
