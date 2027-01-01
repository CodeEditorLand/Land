//! # LibraryStore::Cache::FactScan: typed redb storage of per-file fact-scan records
//!
//! ## Contract
//!
//! - `Path::Fn(Configuration)` is `<Configuration.Directory>/records.redb`.
//! - `Session::Open(Configuration)` creates the cache directory and database
//!   when absent and holds the one write handle of a scan; `Open` refuses an
//!   empty cache directory and is strict about single-writer ownership.
//! - `Session::Open_Advisory(Configuration)` is the scan-facing open: it tries
//!   the strict writer first and, when the writer cannot be opened while the
//!   database file exists, opens a read-only advisory session over the same
//!   database (shared with the writer and following its commits). Writes and
//!   prune become no-ops on that session so a concurrent scan keeps reusing
//!   warm records without failing the scan; `Clear` is an error.
//! - `Session::Read(Key)` returns `Some(Record::Envelope)` only when the stored
//!   value is a well-formed record whose `Schema` is `Hosted::FactScan::Schema`
//!   and whose `Key` equals the lookup key; any missing, malformed, foreign or
//!   undecodable record is `None` (a miss).
//! - `Session::Write(Envelope)` validates the record's schema and key, encodes
//!   it once into the typed binary envelope, returns `Ok(false)` when the
//!   buffered or stored record bytes already equal the encoding (leaving the
//!   stored write timestamp untouched), otherwise buffers the record and
//!   returns `Ok(true)`. A differing or corrupt record under the same key is
//!   healed. Buffered records commit together in one redb write transaction
//!   when the configured batch bound is reached, on `Session::Flush`, on
//!   `Prune`/`Clear`/`Count`/`Keys`, and best-effort when the session drops.
//! - `Session::Remove(Key)` buffers a removal in the same bounded pending
//!   batch, returning `Ok(true)` when a buffered or stored record was removed
//!   and `Ok(false)` when the key was absent or the session is read-only; a
//!   buffered write is cancelled by a removal, a later write cancels a pending
//!   removal, and session reads see a pending removal as a miss. Writes and
//!   removals commit together in one redb write transaction on the same batch
//!   bounds and `Flush` returns how many records were written or removed.
//! - `Session::Collect_Garbage(Keep, Limit)` removes valid current-generation
//!   records whose key is not in the producer's live-key set `Keep` in bounded
//!   redb write chunks; an empty `Keep` is a no-op, `Limit > 0` caps removals
//!   per call, and stale-generation, corrupt, foreign or raw records stay for
//!   `Prune` and the byte budget. A partial/interrupted pass never removes a
//!   live key and leaves the rest for the next call.
//! - `Session::Record_Bytes()` commits buffered records and returns the total
//!   stored record bytes (envelope + payload, excluding the stored write
//!   timestamp) for the sharded session's proportional per-shard prune budget.
//! - `Session::Prune(Max_Bytes, Clock)` commits the buffered records; when
//!   `Max_Bytes > 0` it first removes every record whose envelope `Version`
//!   differs from the configuration `Version` the session was opened with
//!   (stale collector generations), then removes the oldest remaining records
//!   (stored write timestamp, key as tie-break) until the total record bytes
//!   fit the budget; `Max_Bytes == 0` disables the prune and removes nothing;
//!   it returns the number of removed records. `Session::Clear` commits the
//!   buffered records, removes every record and returns the number removed.
//! - `Compact::Fn(Configuration)` schedules the existing cache database through
//!   the shared `Derived::Compact::Schedule` owner with label `fact-cache`
//!   after the session is dropped; the scheduler applies the reclaimable-bytes,
//!   free-page ratio and write-amplification thresholds, skips no-op
//!   compactions and records why-compacted metrics; an absent database is
//!   `Ok(false)` and creates nothing. The stateless `Prune` and `Clear` leaves
//!   schedule compaction after a non-empty removal so the on-disk database
//!   shrinks with the retained rows when the thresholds pass.
//! - `Garbage_Collect::Fn(Configuration, Keep, Limit)` is the stateless GC
//!   leaf: absent database or empty `Keep` is `Ok(0)`; otherwise it opens the
//!   strict session, runs `Session::Collect_Garbage`, drops the session and
//!   schedules compaction through `Compact::Fn` when records were removed.
//! - The stateless `Read`, `Write`, `Prune` and `Clear` leaves open a short
//!   session for one operation; `Write` commits before it returns; `Prune` and
//!   `Clear` return `Ok(0)` and create nothing when the cache database does not
//!   exist.
//! - `MUST` keep the content-addressed key as the redb key, so record identity
//!   is addressable in O(log n) without loading the whole cache.
//! - `MUST` treat every external-data failure as a miss on read; a failed write
//!   or GC is reported to the caller, which counts it and keeps the computed
//!   value.
//! - `Shard` owns the upstream source-group sharded cache:
//!   `Enum`/`Of::Relative`/
//!   `All::Fn`/`Directory::Fn`/`Path::Fn`/`Configuration::Fn`, the sharded
//!   `Session` (one existing single-writer session per shard, routed by
//!   `Relative`), legacy `Migrate::Fn`, stateless per-shard `Prune`/`Clear`/
//!   `Garbage_Collect` and per-shard `Compact`/`Report` through
//!   `Derived::Compact::Schedule`; record keys, record envelopes and the
//!   `Cache::FactScan` table name are unchanged.
//!
//! ## Limits
//!
//! - The envelope is Store-owned compact binary; the payload bytes are
//!   producer-encoded (Rest's `Fact::Scan::Cache::Record::Codec` uses postcard,
//!   never JSON).
//! - `Session` holds the single writer handle; parallel callers share one
//!   session instead of reopening the database per worker. The pending batch is
//!   bounded by `Configuration::Batch_Records` and `Configuration::Batch_Bytes`
//!   (portable Hosted defaults).
//! - Pruning orders by the stored write timestamp; a fresh copy of a cache
//!   keeps its original write timestamps. Stale-generation eviction runs only
//!   when pruning is enabled (`Max_Bytes > 0`); records whose header is not a
//!   well-formed envelope for the key (corrupt, foreign or raw bytes) carry no
//!   version and are evicted only by the byte budget.

pub mod Clear;

pub mod Compact;

pub mod Count;

pub mod Garbage_Collect;

pub mod Keys;

pub mod Path;

pub mod Prune;

pub mod Read;

pub mod Read_Raw;

pub mod Record;

pub mod Session;

pub mod Shard;

pub mod Write;
