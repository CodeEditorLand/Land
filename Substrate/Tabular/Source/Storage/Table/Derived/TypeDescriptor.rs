//! # Tabular::Storage::Table::Derived::TypeDescriptor: canonical TypeDescriptor rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per canonical
//!   `Carrier::Ontology::Descriptor::TypeDescriptor` row keyed by its `TypeID`
//!   (`NoticeID`), encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; rows are projected from the canonical Ontology rows by
//!   `Store::Derived::Ontology` (`Maintain.DeriveTransport.Project.TypeShape`
//!   derives them and `Maintain.Codegen.Transport` publishes them).

/// One typed type-descriptor row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedTypeDescriptor");

use redb::TableDefinition;
