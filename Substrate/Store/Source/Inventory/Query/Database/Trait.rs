//! # Query::Database::Trait: the database every tracked query runs against
//!
//! ## Contract
//!
//! - One database trait MUST be named by every tracked query signature.
//!
//! ## Limits
//!
//! - The trait owns no storage; `Store::DatabaseStoreRow` provides it.

/// The database every tracked query runs against.
#[salsa::db]
pub trait QueryDatabase: salsa::Database {}
