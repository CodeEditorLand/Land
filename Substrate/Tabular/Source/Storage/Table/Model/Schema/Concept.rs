//! # Tabular::Storage::Table::Model::Schema::Concept: Concept

use redb::TableDefinition;

/// One organised store concept: id, title, family, source, definition, status,
/// digest.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Concept");
