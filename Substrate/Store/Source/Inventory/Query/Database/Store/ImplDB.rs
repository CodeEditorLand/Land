//! # Query::Database::Store::ImplDB: store as the query database
//!
//! ## Contract
//!
//! - `impl Trait::Trait for Store::Struct` MUST make the store the database
//!   every tracked query runs against.
//!
//! ## Limits
//!
//! - Delegates to the `salsa::Database` implementation.

#[salsa::db]
impl super::super::Trait::QueryDatabase for super::DatabaseStoreRow {}
