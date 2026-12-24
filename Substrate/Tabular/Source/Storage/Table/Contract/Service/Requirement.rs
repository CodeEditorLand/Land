//! # Tabular::Storage::Table::Contract::Service::Requirement: Requirement

use redb::TableDefinition;

/// An obligation over a landed factor: predicate, expected value, gate and
/// status. status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Requirement");
