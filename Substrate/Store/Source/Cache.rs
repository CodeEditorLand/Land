//! # LibraryStore::Cache: typed redb caches for advisory build state
//!
//! ## Contract
//!
//! - A cache is advisory derived state: a missing, corrupt, stale or pruned
//!   record is always a miss, never an error of the consumer's work.
//! - Each cache owns one typed table in its own bounded redb database below
//!   the configured cache directory, opened through
//!   `Tabular::Storage::Open::Access` in `SingleWriter` mode. The durable
//!   `Knowledge.redb` store never holds cache rows, so pruning or clearing a
//!   cache can never touch committed facts.
//! - `FactScan` owns the per-file Rest fact-scan cache records: a
//!   content-addressed key maps to a typed binary record envelope
//!   (`Schema`, `Key`, `Version`, `Relative`, `Content_SHA256`,
//!   `Kinds_SHA256`, `Enums_SHA256`, compact binary payload) with a stored
//!   write timestamp for bounded oldest-first pruning.
//! - One held `FactScan::Session` is the single writer handle of one scan:
//!   parallel workers share it, every write commits in its own redb write
//!   transaction, and reads use redb read transactions. A second process
//!   opening the same cache waits through the shared single-writer lock and
//!   fails after a bounded wait.
//!
//! ## Limits
//!
//! - The cache owns storage and identity validation only; keys, record
//!   identity matching, collector versions and payload semantics stay with
//!   `Hosted::FactScan` and the producing Element.
//! - Records are not fsynced beyond redb's commit policy; a lost record costs
//!   one recomputation.

pub mod FactScan;
