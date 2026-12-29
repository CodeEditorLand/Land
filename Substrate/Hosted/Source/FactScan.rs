//! # Hosted::FactScan: reusable content-addressed per-file fact-scan cache
//!
//! ## Contract
//!
//! - `Schema` is the record envelope schema tag (`land.fact-cache/1`); a record
//!   with any other tag is a miss.
//! - `Configuration::Struct` holds whether the cache is enabled, its directory,
//!   its byte budget (`0` disables pruning), the collector version every key
//!   carries and the scan thread count (`0` = the process-wide rayon pool).
//!   `Configuration::Resolve::Fn(Fallback_Directory, Version)` reads the
//!   environment gate and overrides with safe defaults (off, the configured
//!   target's `fact-cache` directory, 512 MiB, the supplied version and the
//!   global pool).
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
//! - `Store` owns `<Directory>/records/<first two key chars>/<Key>.json`:
//!   `Read::Fn` treats a missing, unreadable, malformed or foreign record as a
//!   miss; `Write::Fn` writes through a unique temporary sibling and rename,
//!   returns `Ok(false)` for identical existing bytes and heals a differing
//!   record; `Prune::Fn` and `Clear::Fn` take an injected `Hosted::Time::Clock`
//!   for lock wait, stale-lock age and file ages; `Prune::Fn` removes abandoned
//!   `*.tmp` files older than one hour and oldest records over the byte budget;
//!   `Clear::Fn` removes every record and temporary file below `records/`.
//! - `Lock::Exclusive::Fn` is the cross-process ownership primitive: an
//!   exclusive `create_new` lock file with pid/timestamp, bounded wait, stale
//!   takeover (dead recorded PID immediately through
//!   `Hosted::Platform::Process::Is_Alive`, modification-time age as the
//!   fallback for unparseable/foreign locks) and an RAII guard that removes
//!   the file on drop. `Prune` and `Clear` take the cache lock
//!   (`<Directory>/cache.lock`); record reads and writes stay lock-free
//!   because records are immutable and content-addressed.
//! - `Parallel::{Run, Threads}` bound a scan's rayon pool to
//!   `1..=Configuration::Max_Threads` and fall back to the process-wide pool
//!   when a local pool cannot be built.
//! - `Stats::Struct` is the typed, plain-data counter and timing snapshot of
//!   one scan pass; `Stats::Line` renders one tab-free `key=value` diagnostic
//!   line.
//! - `MUST NOT` write anything outside the configured cache directory; the
//!   cache is advisory and a missing, corrupt or stale record is always a miss.
//!
//! ## Limits
//!
//! - No fsync: a lost record only costs one recomputation.
//! - Pruning is best effort per file; a failed removal is a skipped file. A
//!   concurrent prune racing a reader can only turn that read into a miss.
//! - A record is a JSON document (serde_json), not a compressed format.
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

pub mod Store;

pub mod Version;

/// Record schema tag shared by every fact-scan cache record.
pub const Schema:&str = "land.fact-cache/1";

/// Directory name holding the sharded record files below the cache directory.
pub const Record_Directory:&str = "records";

/// Lock file name used by cache GC (`Prune`) and `Clear`.
pub const Lock_File:&str = "cache.lock";
