//! # Tabular::Storage::Table::Model::State::Decision: Decision

use redb::TableDefinition;

/// One decision about a subject: waiver, stub, refusal or mapping.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Decision");
