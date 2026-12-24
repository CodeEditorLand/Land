//! # Tabular::Storage::Table::Foundation::Store::Generation: Generation

use redb::TableDefinition;

/// One generated artifact: id, owner, inputs, output, renderer, producer and
/// status.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Generation");
