//! # Query::Database::Store: the in-process store
//!
//! ## Contract
//!
//! - One in-process salsa store MUST back every query; nothing is written to
//!   disk.
//!
//! ## Limits
//!
//! - The store lives in one process and dies with it.

pub mod ImplSalsaDatabase;

pub mod ImplDB;

/// The in-process store.
#[salsa::db]
#[derive(Default, Clone)]
pub struct Struct {
	/// Salsa's own storage for this database.
	pub storage:salsa::Storage<Self>,
}
