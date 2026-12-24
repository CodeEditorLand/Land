//! # Tabular::Storage::Table::Model::State::Reference: Reference

use redb::TableDefinition;

/// One external reference model: id, source, path, concepts, family.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reference");
