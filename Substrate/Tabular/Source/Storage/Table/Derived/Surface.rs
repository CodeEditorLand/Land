//! # Tabular::Storage::Table::Derived::Surface: generated surface and override rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per generated surface row, authored
//!   override row, Native handler row and summary row derived from the
//!   upstream VS Code facts and the typed surface policy, keyed by
//!   `<RowKind>/<Surface>` (and `Summary`) and encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row derivation and projection emission live in
//!   `Maintain.Codegen.Surface`.

/// One typed surface row.
pub const Const:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedSurface");

use redb::TableDefinition;
