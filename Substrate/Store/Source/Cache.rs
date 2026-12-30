//! # LibraryStore::Cache: typed redb caches for advisory build state
//!
//! ## Contract
//!
//! - A cache is advisory derived state: a missing, corrupt, stale or pruned
//!   record is always a miss, never an error of the consumer's work.
//! - Each cache owns one typed table in its own bounded redb database below the
//!   configured cache directory, opened through
//!   `Tabular::Storage::Open::Access` in `SingleWriter` mode. The durable
//!   `Knowledge.redb` store never holds cache rows, so pruning or clearing a
//!   cache can never touch committed facts.
//! - `FactScan` owns the per-file Rest fact-scan cache records: a
//!   content-addressed key maps to a typed binary record envelope (`Schema`,
//!   `Key`, `Version`, `Relative`, `Content_SHA256`, `Kinds_SHA256`,
//!   `Enums_SHA256`, compact binary payload) with a stored write timestamp for
//!   bounded oldest-first pruning.
//! - One held `FactScan::Session` is the single writer handle of one scan:
//!   parallel workers share it, writes buffer in a bounded batch and commit
//!   together in one redb write transaction, and reads use redb read
//!   transactions. A second process opening the same cache waits through the
//!   shared single-writer lock; when the wait is refused the scan-facing
//!   `Session::Open_Advisory` falls back to a read-only advisory session that
//!   still reuses warm records while skipping writes and prune.
//! - Pruning or clearing rows reclaims freed database pages:
//!   `FactScan::Compact` schedules the cache database through the shared
//!   `Derived::Compact` owner once the session is dropped (reclaimable-bytes,
//!   free-page ratio and write-amplification thresholds, no-op suppression and
//!   why-compacted metrics), and the stateless `Prune`/`Clear` leaves schedule
//!   after a non-empty removal, so the on-disk cache stays bounded with its
//!   retained rows while freed pages below the thresholds are reused by later
//!   writes.
//! - Evaluated migration into `Knowledge.redb` was rejected: the durable store
//!   has its own single writer, commit durability and committed-fact tables,
//!   while cache rows are advisory, prunable and must never share that writer
//!   lock, crash domain or prune/clear path. The cache keeps its own
//!   Store-owned bounded `records.redb` opened through the shared typed
//!   `Tabular::Storage::Open` owner.
//!
//! ## Limits
//!
//! - The cache owns storage and identity validation only; keys, record identity
//!   matching, collector versions and payload semantics stay with
//!   `Hosted::FactScan` and the producing Element.
//! - Records are not fsynced beyond redb's commit policy; a lost record costs
//!   one recomputation.

pub mod FactScan;
