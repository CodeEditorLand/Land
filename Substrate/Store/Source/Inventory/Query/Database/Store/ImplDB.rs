//! # Query::Database::Store::ImplDB: store as the query database
//!
//! ## Contract
//!
//! - `impl Trait::QueryDatabase for Store::DatabaseStoreRow` MUST make the store the database
//!   every tracked query runs against.
//!
//! ## Limits
//!
//! - Delegates to the `salsa::Database` implementation.

#[salsa::db]
impl super::super::Trait::QueryDatabase for super::DatabaseStoreRow {}
