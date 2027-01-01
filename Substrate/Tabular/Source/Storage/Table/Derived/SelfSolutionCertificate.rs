//! # Tabular::Storage::Table::Derived::SelfSolutionCertificate: the canonical self-solution certificate rows
//!
//! ## Contract
//! - `Const` MUST hold one typed SelfSolutionCertificate row per canonical
//!   self-solution certificate derived by `Derivation::SelfSolution` and
//!   emitted by Maintain, keyed by certificate/subject ID and encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//! - Definition only; derivation and publication live in the self-solution
//!   owner.

/// One typed SelfSolutionCertificate row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedSelfSolutionCertificate");

use redb::TableDefinition;
