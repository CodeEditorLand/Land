//! # Tabular::Storage::Table::Derived::KnowledgeDCEState: knowledge-DCE state rows

/// One typed row of the knowledge-driven DCE state, keyed by its state section
/// and identity (`State`, `Stage/<Name>`, `Services`).
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedKnowledgeDCEState");

use redb::TableDefinition;
