//! # Tabular::Storage::Table::Model::State::Reference: Reference

/// One external reference model: id, source, path, concepts, family.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reference");

use redb::TableDefinition;
