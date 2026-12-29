//! # LibraryStore::Cache::FactScan: typed redb storage of per-file fact-scan records
//!
//! ## Contract
//!
//! - `Path::Fn(Configuration)` is `<Configuration.Directory>/records.redb`.
//! - `Session::Open(Configuration)` creates the cache directory and database
//!   when absent and holds the one write handle of a scan; `Open` refuses an
//!   empty cache directory.
//! - `Session::Read(Key)` returns `Some(Record::Envelope)` only when the
//!   stored value is a well-formed record whose `Schema` is
//!   `Hosted::FactScan::Schema` and whose `Key` equals the lookup key; any
//!   missing, malformed, foreign or undecodable record is `None` (a miss).
//! - `Session::Write(Envelope)` validates the record's schema and key, encodes
//!   it once into the typed binary envelope, returns `Ok(false)` when the
//!   stored record bytes already equal the encoding (leaving the stored write
//!   timestamp untouched), otherwise replaces the stored bytes atomically in
//!   one redb write transaction and returns `Ok(true)`. A differing or corrupt
//!   record under the same key is healed.
//! - `Session::Prune(Max_Bytes, Clock)` removes the oldest records (stored
//!   write timestamp, key as tie-break) until the total record bytes fit the
//!   budget; `Max_Bytes == 0` disables the budget; it returns the number of
//!   removed records. `Session::Clear` removes every record and returns the
//!   number removed.
//! - The stateless `Read`, `Write`, `Prune` and `Clear` leaves open a short
//!   session for one operation; `Prune` and `Clear` return `Ok(0)` and create
//!   nothing when the cache database does not exist.
//! - `MUST` keep the content-addressed key as the redb key, so record identity
//!   is addressable in O(log n) without loading the whole cache.
//! - `MUST` treat every external-data failure as a miss on read; a failed
//!   write or GC is reported to the caller, which counts it and keeps the
//!   computed value.
//!
//! ## Limits
//!
//! - The envelope is Store-owned compact binary; the payload bytes are
//!   producer-encoded (Rest's `Fact::Scan::Cache::Record::Codec` uses postcard,
//!   never JSON).
//! - `Session` holds the single writer handle; parallel callers share one
//!   session instead of reopening the database per worker.
//! - Pruning orders by the stored write timestamp; a fresh copy of a cache
//!   keeps its original write timestamps.

pub mod Clear;

pub mod Count;

pub mod Keys;

pub mod Path;

pub mod Prune;

pub mod Read;

pub mod Read_Raw;

pub mod Record;

pub mod Session;

pub mod Write;
