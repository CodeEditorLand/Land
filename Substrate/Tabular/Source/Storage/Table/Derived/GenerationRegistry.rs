//! # Tabular::Storage::Table::Derived::GenerationRegistry: generation registry rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per generation registry record (header,
//!   owner, generator, artifact, finding, overlap and splice allowlist entry)
//!   keyed by its section and semantic identity, encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row shape is projected from the typed Maintain
//!   `Registry` tables and read by the Exchange `Generation` catalog.

/// One typed generation registry row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedGenerationRegistry");

use redb::TableDefinition;
