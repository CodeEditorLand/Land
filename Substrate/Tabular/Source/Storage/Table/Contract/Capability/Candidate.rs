//! # Tabular::Storage::Table::Contract::Capability::Candidate: Candidate

use redb::TableDefinition;

/// A proposal awaiting admission: subject, kind, evidence, gate, status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Candidate");
