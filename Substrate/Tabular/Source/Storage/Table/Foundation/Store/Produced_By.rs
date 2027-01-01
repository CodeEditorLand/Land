//! # Tabular::Storage::Table::Foundation::Store::Produced_By: Produced_By

/// Which tool produced an artefact, at which profile, under which freeze lock.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Produced_By");

use redb::TableDefinition;
