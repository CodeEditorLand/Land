//! # Tabular::Storage::Table::Knowledge::ContainerFacet: ContainerFacet

/// One persisted ContainerFacet row: a canonical FacetRow keyed by the closed
/// NoticeFacet family.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("KnowledgeContainerFacet");

use redb::TableDefinition;
