//! # Tabular::Storage::Table::Contract::Capability::Capability: Capability

use redb::TableDefinition;

/// A capability a composition may provide: provider, compiled flag, feature,
/// tokens.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Capability");
