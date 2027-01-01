//! # Tabular::Storage::Table::Derived::ImplementationState: implementation-state ledger rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per implementation-state ledger entry
//!   (metadata, states, transitions, invariants, sources, module trees, counts,
//!   rows, missing ids, in-flight changes, candidates, verification and
//!   completed changes), keyed by `<Section>/<Identity>` and encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row shape and projection live in Maintain's
//!   `Derive::Implementation::Derive::Rows`.

/// One typed implementation-state ledger row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedImplementationState");

use redb::TableDefinition;
