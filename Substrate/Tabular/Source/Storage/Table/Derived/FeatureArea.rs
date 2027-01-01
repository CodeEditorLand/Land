//! # Tabular::Storage::Table::Derived::FeatureArea: canonical feature taxonomy rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed feature row per upstream `FeatureArea` row
//!   keyed by its `FeatureID`, encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definitions only; rows are projected from the canonical taxonomy by
//!   `Maintain.FeatureCoverage` and published by that derivation.

/// One typed feature taxonomy row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedFeatureArea");

use redb::TableDefinition;
