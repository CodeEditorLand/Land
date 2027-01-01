//! # Carrier::Ontology::Migration: typed nomenclature classification and migration manifest
//!
//! ## Contract
//!
//! - Typed migration manifest for every inventoried first-party Land type into
//!   the Canonical Type Ontology + Container/Carrier algebra:
//!   `MigrationStatus`, `CompatibilityRequirement`, `DeclarationKind`,
//!   `DeclarationOrigin`, `FieldChange`, `FieldTransitionRow`,
//!   `MigrationClassification` groups, `MigrationEntry` static rows and
//!   `MigrationEntryRow` owned rows in the single `MigrationRegistry` keyed by
//!   `TypeID`.
//! - Manifest rows live in sharded `Manifest/*` modules (CommonCore, Common,
//!   CarrierCore, Substrate, Maintain, Rest, Mountain, Elements, TypeScript,
//!   Generated); the file-granular module inventory lives in sharded
//!   `Modules/*` modules.
//! - Every row carries old_name, canonical_name, family/category/meta-type,
//!   roles, capabilities, declaration, origin, old/new path, typed old/new
//!   fields, compatibility requirement, dependencies, rationale and status; no
//!   stringly `HashMap<String, String>`.
//! - Validation lives in `Validation`; the registry bridges to canonical
//!   `TypeDescriptor` rows and the canonical `TypeRegistry` view; behavior
//!   tests live in `Test`.
//!
//! ## Limits
//!
//! - Static classification and migration manifest only; consumer renames and
//!   generated projections are propagated by their owning conversion tasks.

pub mod Status;

pub mod Compatibility;

pub mod Entry;

pub mod Classification;

pub mod Manifest;

pub mod Modules;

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
