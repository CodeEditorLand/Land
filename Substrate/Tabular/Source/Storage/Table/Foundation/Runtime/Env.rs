//! # Tabular::Storage::Table::Foundation::Runtime::Env: Env

use redb::TableDefinition;

/// One env key: key, profiles, value.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Env");
