//! # Tabular::Storage::Table::Derived::KnowledgeDCEPlan: knowledge-DCE plan rows

/// One typed row of the knowledge-driven DCE plan, keyed by its plan section
/// and identity (`Summary`, `Overlay/<Name>`, `Profile/<Name>`,
/// `Variant/<Profile>+<Overlay>`).
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedKnowledgeDCEPlan");

use redb::TableDefinition;
