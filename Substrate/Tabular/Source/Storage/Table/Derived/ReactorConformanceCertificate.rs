//! # Tabular::Storage::Table::Derived::ReactorConformanceCertificate: Reactor conformance certificate rows
//!
//! ## Contract
//!
//! - `Const` MUST hold one typed row per recorded Reactor conformance
//!   certificate plus the report-level summary row, keyed by `Report` or
//!   `Certificate/<Endpoint>\u{1f}<Family>` and encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//!
//! - Definition only; the row shape and report summary live in the Mountain
//!   `ReactorConformance::Report::Export` producer and the Maintain
//!   `Derivation::Conformance` reader.

/// One typed Reactor conformance certificate row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedReactorConformanceCertificate");

use redb::TableDefinition;
