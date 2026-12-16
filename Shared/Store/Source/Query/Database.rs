//! # Query::Database: the store a tracked query is evaluated in
//!
//! ## What this is
//!
//! Salsa's storage, wrapped once, and the `DB` trait every query asks for.
//!
//! ## Why it exists
//!
//! A query signature names `&dyn DB` rather than the concrete database, so the
//! same query runs against a fresh store, a warm store and a test store without
//! knowing which it received.
//!
//! ## What it refuses
//!
//! - A durable cache: this store lives in one process and dies with it; nothing
//!   here is written to disk.
//! - A second database type: one store, one trait, so a query cannot be written
//!   against a variant that only some callers can build.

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
