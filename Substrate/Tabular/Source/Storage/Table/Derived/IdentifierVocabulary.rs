//! # Tabular::Storage::Table::Derived::IdentifierVocabulary: derived identifier vocabulary rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per store-backed VS Code identifier, keyed
//!   by `<Vocabulary>/<ExactIdentifier>` and encoded by
//!   `LibraryStore::Derived::Codec`.
//! - The compile-time folded `LanguageID` enum is not stored here; it stays in
//!   `Common::Generated::IdentifierVocabulary`.
//!
//! ## Limits
//!
//! - Definition only; the row shape and typed view live in
//!   `Common::Vocabulary::{Entry, View}` and the producer in `Maintain Codegen
//!   Identity`.

/// One typed identifier row of the derived vocabulary table.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedIdentifierVocabulary");

use redb::TableDefinition;
