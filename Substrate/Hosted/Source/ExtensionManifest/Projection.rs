//! # Hosted::ExtensionManifest::Projection: manifest fact, contribution and normalized wire-row projections
//!
//! ## Contract
//!
//! - `ToFactRow::Fn(&Manifest::Struct, <Directory>) -> Value`: projects the
//!   exact `Land.VSCodeContributions/1` manifest row Rest publishes.
//! - `ContributionRows::Fn(&Manifest::Struct) -> Value`: projects the
//!   normalized activation and contribution rows onto the camelCase wire
//!   boundary Mountain and Cocoon consume.
//! - `Normalized::Fn(&Manifest::Struct) -> Value`: projects the typed manifest
//!   into the camelCase normalized extension row tagged
//!   `Land.ExtensionManifest/1` (identity, entries, engines, contributes,
//!   activation events, contribution rows and every manifest metadata field
//!   Mountain's `ExtensionDescriptionStateDTO` and Cocoon's InitData carry);
//!   optional fields are omitted when absent so the row preserves the raw
//!   manifest's absent-versus-empty distinction.
//! - `ParseNormalized::Fn(&Value) -> Option<Manifest::Struct>`: consumes one
//!   `Land.ExtensionManifest/1` normalized row back into the typed manifest;
//!   `None` for a foreign schema, a missing identity or a malformed typed
//!   contribution row.
//!
//! ## Limits
//!
//! - Pure value projections; callers own persistence and legacy fallback.

pub mod ContributionRows;

pub mod Normalized;

pub mod ParseNormalized;

pub mod ToFactRow;
