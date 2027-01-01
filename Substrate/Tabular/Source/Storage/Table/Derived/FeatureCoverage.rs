//! # Tabular::Storage::Table::Derived::FeatureCoverage: per-profile feature coverage cells
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed coverage cell per `(FeatureID, profile)` keyed
//!   by `Feature/<FeatureID>@<Profile>`, encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definitions only; cells are derived and published by
//!   `Maintain.FeatureCoverage`.

/// One typed feature coverage cell.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedFeatureCoverage");

use redb::TableDefinition;
