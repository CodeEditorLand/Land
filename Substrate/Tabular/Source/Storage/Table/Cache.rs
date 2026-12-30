//! # Tabular::Storage::Table::Cache: typed advisory cache tables
//!
//! ## Contract
//!
//! - Each child `Const` MUST be a `TableDefinition<'static, &'static str,
//!   &'static [u8]>`; the key is the cache's content-addressed record key and
//!   the value is the versioned compact binary cache record owned by
//!   `LibraryStore::Cache`.
//! - Values MUST NOT be JSON: the only encoder and decoder is
//!   `LibraryStore::Cache::FactScan::Record`.
//! - Cache tables live in their own bounded redb database, never in the durable
//!   `Knowledge.redb` store: a cache record is advisory and may be lost, pruned
//!   or cleared without affecting committed facts.
//!
//! ## Limits
//!
//! - Definitions only; record codecs, sessions, validation and GC live in
//!   `LibraryStore::Cache`.

pub mod FactScan;
