//! # Carrier::Ontology::Migration::Inventory: derived source-inventory rows and snapshot laws
//!
//! ## Contract
//!
//! - `FileRow`, `ModuleRow`, `DeclarationRow` and `TestRow` are the pure typed
//!   derived inventory rows; `Snapshot::Struct` carries one complete derived
//!   snapshot and its validation/lookup laws. The same row layout is published
//!   by Maintain as the single `SourceInventory` kind in Target/Knowledge.redb.
//! - `Language` and `TestKind` are closed labels; `Resolve` maps curated rows to
//!   current declarations (exact stable TypeID, explicit NewPath pin or
//!   allowed Removed/Deprecated absence); `Validate` enforces row identity,
//!   digest shape, unique keys and file references.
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

pub mod Snapshot;

pub mod Validate;

pub mod Resolve;
