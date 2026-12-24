//! # LibraryStore::Inventory::Addresses: the S2 address families, their tracked queries and their joins
//!
//! Router for the address children; each child owns its contract.

#[path = "Join.rs"]
pub mod Join;

#[cfg(feature = "Query")]
#[path = "Query.rs"]
pub mod Query;

#[path = "S2.rs"]
pub mod S2;
