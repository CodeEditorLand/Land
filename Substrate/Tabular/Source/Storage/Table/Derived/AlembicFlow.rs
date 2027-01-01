//! # Tabular::Storage::Table::Derived::AlembicFlow: the canonical alembic flow rows
//!
//! ## Contract
//! - `Const` MUST hold one typed AlembicFlow row per canonical alembic flow
//!   derived from `Carrier::AlembicModel::Seed_Register()` by the Alembic
//!   register projection (`Maintain.Codegen.Alembic`), keyed by `FlowID` and
//!   encoded by `LibraryStore::Derived::Codec`.
//!
//! ## Limits
//! - Definition only; row projection and publication live in
//!   `LibraryStore::Derived::Alembic`.

/// One typed AlembicFlow row.
pub const Const: TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("DerivedAlembicFlow");

use redb::TableDefinition;
