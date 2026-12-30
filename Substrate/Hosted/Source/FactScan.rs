//! # Hosted::FactScan: reusable content-addressed per-file fact-scan cache
//!
//! ## Contract
//!
//! - `Schema` is the record envelope schema tag (`land.fact-cache/1`); a record
//!   with any other tag is a miss.
//! - `Configuration::Struct` holds whether the cache is enabled, its directory,
//!   its byte budget (`0` disables pruning), the collector version every key
//!   carries, the scan thread count (`0` = the process-wide rayon pool) and the
//!   bounded commit batch (`Batch_Records`, `Batch_Bytes`; `0` disables that
//!   bound). `Configuration::Resolve::Fn(Fallback_Directory, Version)` reads
//!   the environment gate and overrides with safe defaults (on, the configured
//!   target's `fact-cache` directory, 512 MiB, the supplied version, the global
//!   pool and the portable batch bounds).
//! - `Version::Fn(Collector_Version, Package_Version)` stamps the collector
//!   constant, package version and running executable size/mtime so a rebuilt
//!   binary stops matching older records without deleting them.
//! - `Key::Of(Schema, Kind, Version, Relative, Content_SHA256, Extras)` is the
//!   one NUL-separated content-addressed key owner; `Digest::JSON` and
//!   `Digest::Pairs` are the shared digest helpers for structured key material.
//! - `Record::Struct<Payload>` is the generic identity envelope (`Schema`,
//!   `Key`, `Version`, `Relative`, `Content_SHA256`, `Kinds_SHA256`,
//!   `Enums_SHA256`, `Data`); a decoded record is accepted only when every
//!   identity field equals the lookup that produced it. Payload validation
//!   stays with the producer.
//! - `Lock::Exclusive::Fn` is the cross-process ownership primitive: an
//!   exclusive `create_new` lock file with pid/timestamp, bounded wait, stale
//!   takeover (dead recorded PID immediately through
//!   `Hosted::Platform::Process::Is_Alive`, modification-time age as the
//!   fallback for unparseable/foreign locks) and an RAII guard that removes
//!   the file on drop. `Fact::Stage` and `Facts::Ensure` use this owner for
//!   their cross-process generation locks.
//! - `Parallel::{Run, Threads}` bound a scan's rayon pool to
//!   `1..=Configuration::Max_Threads` and fall back to the process-wide pool
//!   when a local pool cannot be built.
//! - `Stats::Struct` is the typed, plain-data counter and timing snapshot of
//!   one scan pass; `Stats::Line` renders one tab-free `key=value` diagnostic
//!   line.
//! - This owner is storage-agnostic: it owns the content-addressed key, the
//!   record identity envelope, the collector version, the cross-process lock,
//!   the bounded parallel runner, the scan counters and the cache
//!   configuration. Hosted cannot depend on Store, so the typed redb storage
//!   of records belongs to `Store::Cache::FactScan`; Rest's
//!   `Fact::Scan::Cache` is the thin facade that binds its payload to that
//!   storage. There is no second cache: the JSON file store is retired.
//! - `MUST NOT` write anything itself; the cache is advisory and a missing,
//!   corrupt or stale record is always a miss.
//!
//! ## Limits
//!
//! - No fsync: a lost record only costs one recomputation.
//! - The key trusts `Version`; a collector change without a version bump or
//!   binary rebuild is not detected.
//! - The lock is advisory: it serializes cooperative users of this primitive,
//!   not arbitrary external writers. A lock older than the caller's stale
//!   threshold may be taken over by another process.

pub mod Configuration;

pub mod Digest;

pub mod Key;

pub mod Lock;

pub mod Parallel;

pub mod Record;

pub mod Stats;

pub mod Version;

/// Record schema tag shared by every fact-scan cache record.
pub const Schema:&str = "land.fact-cache/1";
