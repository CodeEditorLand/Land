//! # Carrier::Ontology::Migration: curated nomenclature classification and migration metadata over derived inventory
//!
//! ## Contract
//!
//! - Curated migration metadata is keyed by stable legacy `TypeID`:
//!   `CuratedEntry::Struct` carries only canonical name, explicit `NewPath`
//!   pin, classification group id, typed dependencies and field transitions.
//!   `MigrationEntry::Struct` remains the transitional legacy shard row while
//!   Manifest shards migrate; `Manifest::Curated()` projects curated rows.
//! - Derived inventory is supplied as pure typed `Inventory::Snapshot` rows
//!   (files, modules, declarations, tests) from Maintain/Store::Derived; no
//!   Carrier API reads Store or Maintain and no generated Rust inventory shard
//!   lives here.
//! - `MigrationRegistry` joins curated rows with a supplied snapshot into
//!   `MigrationEntryRow` rows keyed by `TypeID`; `Validation::Validate_Curated`
//!   and `Validation::Validate_Join` enforce the curated and join laws;
//!   `Rename::Propagation_Map` builds typed propagation rows from curated rows
//!   plus the snapshot. Unresolved curated rows fail the join unless their
//!   status is Removed/Deprecated; derived-only declarations are reported as
//!   inventory-only.
//! - `Classification::GROUPS`, `Status`, `Compatibility`, `Manifest::SHARDS`
//!   (transitional legacy rows), `Modules`, `Registry`, `Rename` and the tests
//!   remain the canonical owners for their contracts; validation lives in
//!   `Validation`.
//!
//! ## Limits
//!
//! - Curated metadata, pure inventory row schemas and join laws only; derived
//!   inventory generation/publication and module coverage live in Maintain and
//!   Store::Derived, and consumer renames are propagated by their owning tasks.

pub mod Status;

pub mod Compatibility;

pub mod Entry;

pub mod CuratedEntry;

pub mod Classification;

pub mod Manifest;

pub mod Modules;

pub mod Inventory;

pub mod Registry;

pub mod Validation;

pub mod Rename;

#[cfg(test)]
#[path = "Migration/Test.rs"]
mod Test;

pub use Status::MigrationStatus;
pub use Compatibility::CompatibilityRequirement;
pub use Entry::{
	DeclarationKind,
	DeclarationOrigin,
	FieldChange,
	FieldTransitionRow,
	MigrationEntry,
	MigrationEntryRow,
};
pub use Classification::{ClassificationID, GROUPS, MigrationClassification};
pub use Registry::{MigrationRegistry, MigrationSummary};
pub use Modules::ModuleFileRow;
pub use Rename::{PinUpstream, PropagationMap, RenameBatch, RenameCertificate};
