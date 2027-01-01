//! # Query::Database::Store::ImplSalsaDatabase: store as a salsa database
//!
//! ## Contract
//!
//! - `impl salsa::Database for Store::DatabaseStoreRow` MUST make the store a salsa
//!   database.
//!
//! ## Limits
//!
//! - Delegates to `salsa::Storage`.

#[salsa::db]
impl salsa::Database for super::DatabaseStoreRow {}
