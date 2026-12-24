//! # Tabular::Storage::Table::Model::Boundary::Schedule: Schedule

use redb::TableDefinition;

/// A reducer or procedure triggered at a time: id, at, target, kind, repeat.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Schedule");
