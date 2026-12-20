//! # Query::Database: the store a tracked query is evaluated in
//!
//! ## Contract
//!
//! - One salsa store and the `DB` trait MUST back every query; query signatures
//!   name `&dyn DB`.
//! - A durable cache MUST be refused; nothing here is written to disk; a second
//!   database type MUST be refused.
//!
//! ## Limits
//!
//! - The store lives in one process and dies with it.
//! - One store, one trait; a query cannot be written against a variant only
//!   some callers build.

/// The database every tracked query runs against.
#[salsa::db]
pub trait DB: salsa::Database {}

/// The in-process store.
#[salsa::db]
#[derive(Default, Clone)]
pub struct Store {

	/// Salsa's own storage for this database.
	pub storage:salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Store {}

#[salsa::db]
impl DB for Store {}
