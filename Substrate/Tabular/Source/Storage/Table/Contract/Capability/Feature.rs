//! # Tabular::Storage::Table::Contract::Capability::Feature: Feature

use redb::TableDefinition;

/// One feature: id, element, capability, reducer, macro, checks, rails.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Feature");
