//! # Query::Database: the store a tracked query is evaluated in
//!
//! ## Contract
//!
//! - One salsa store (`Store::DatabaseStoreRow`) and the `Trait::QueryDatabase`
//!   trait MUST back every query; query signatures name `&dyn
//!   Trait::QueryDatabase`.
//! - A durable cache MUST be refused; nothing here is written to disk; a second
//!   database type MUST be refused.
//!
//! ## Limits
//!
//! - The store lives in one process and dies with it.
//! - One store, one trait; a query cannot be written against a variant only
//!   some callers build.

#[path = "Database/Trait.rs"]
pub mod Trait;

#[path = "Database/Store.rs"]
pub mod Store;
