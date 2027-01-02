//! # Carrier::Ontology::Migration::Inventory: derived source-inventory rows and snapshot laws
//!
//! ## Contract
//!
//! - `FileRow`, `ModuleRow`, `DeclarationRow` and `TestRow` are the base typed
//!   derived inventory rows; `ItemRow`, `ImportRow`, `ExportRow`, `CrateRow`,
//!   `CargoFeatureRow` and `CargoTargetRow` extend the facts kernel with
//!   item declarations, imports/exports and Cargo crate/feature/target facts;
//!   `Snapshot::Struct` carries one complete derived snapshot and its
//!   validation/lookup laws. The same row layout is published by Maintain as
//!   the single `SourceInventory` kind in Target/Knowledge.redb using the
//!   existing declared columns (`RowKind` discriminates the family).
//! - `Language`, `TestKind`, `ItemKind`, `CargoTargetKind` and `AnchorKind`
//!   are closed labels; `Query` exposes typed lookups and `<Path>#<Symbol>`
//!   anchor resolution over one snapshot; `Resolve` maps curated rows to
//!   current declarations through the typed declaration queries (exact stable
//!   TypeID, explicit NewPath pin or allowed Removed/Deprecated absence);
//!   `Validate` enforces row identity, digest shape, unique keys and file
//!   references.
//! - No Store or Maintain dependency: Carrier owns the row schema and laws;
//!   Maintain derives/publishes and Store persists typed rows.
//!
//! ## Limits
//!
//! - In-memory typed rows only; scanning/publishing lives in Maintain and
//!   Store::Derived; no file I/O or generation here.

pub mod Language;

pub mod TestKind;

pub mod FileRow;

pub mod ModuleRow;

pub mod DeclarationRow;

pub mod TestRow;

pub mod ItemKind;

pub mod ItemRow;

pub mod ImportRow;

pub mod ExportRow;

pub mod CrateRow;

pub mod CargoFeatureRow;

pub mod CargoTargetKind;

pub mod CargoTargetRow;

pub mod AnchorKind;

pub mod Anchor;

pub mod Tier;

pub mod Feature;

pub mod RoutePreset;

pub mod IpcRoute;

pub mod RestPreset;

pub mod RestProjection;

pub mod NoticeKind;

pub mod DocAnchor;

pub mod FactFamily;

pub mod FactRow;

pub mod Signature;

pub mod Route;

pub mod Wire;

pub mod SchemaColumn;

pub mod Schema;

pub mod GeneratedArtifact;

pub mod FeatureGate;

pub mod Ownership;

pub mod ModuleEdgeKind;

pub mod ModuleEdge;

pub mod Snapshot;

pub mod Query;

pub mod Validate;

pub mod Resolve;
