//! # Tabular::Storage::Table::Derived::AlembicBenchmarkReport: the canonical alembic benchmark report rows
//!
//! ## Contract
//! - `Const` MUST hold one typed AlembicBenchmarkReport row keyed by `ReportID`
//!   derived from `Carrier::AlembicRegister::To_Benchmark_Report()` by the
//!   Alembic register projection (`Maintain.Codegen.Alembic`), encoded by
//!   `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//! - Definition only; row projection and publication live in
//!   `LibraryStore::Derived::Alembic`.

/// One typed AlembicBenchmarkReport row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedAlembicBenchmarkReport");

use redb::TableDefinition;
