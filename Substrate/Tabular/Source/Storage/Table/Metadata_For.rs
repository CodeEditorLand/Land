//! # Tabular::Storage::Table::Metadata_For: the per-projection metadata key
//!
//! ## Contract
//!
//! - `Fn(<Projection>)` MUST return `Metadata/<Projection>` so two projections
//!   in one store do not overwrite each other's schema, scope and coverage.
//!
//! ## Limits
//!
//! - Pure string builder; no store read.

use redb::TableDefinition;

/// The metadata key for one projection, so two projections in one store do not
/// overwrite each other's schema, scope and coverage.
pub fn Fn(Projection:&str) -> String {
	format!("Metadata/{Projection}")
}
