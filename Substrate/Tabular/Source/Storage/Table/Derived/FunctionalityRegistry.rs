//! # Tabular::Storage::Table::Derived::FunctionalityRegistry: canonical Functionality rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per canonical `Carrier::Functionality` row
//!   keyed by its `ID`, encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; rows are projected from
//!   `Maintain::Functionality::Catalog` and published by the Maintain
//!   derivation graph.

/// One typed functionality registry row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedFunctionalityRegistry");

use redb::TableDefinition;
