//! # Hosted::FactScan::Store: record paths, reads, atomic writes, GC and clear
//!
//! ## Contract
//!
//! - `Path::Fn(<Configuration>, <Key>)`: `<Directory>/records/<first two key
//!   chars>/<Key>.json`.
//! - `Read::Fn(<Configuration>, <Key>) -> Option<Record::Struct<Payload>>`:
//!   reads and decodes one record; a missing, unreadable or undecodable record
//!   is `None`.
//! - `Write::Fn(<Configuration>, <Record>) -> Result<bool, String>`: writes the
//!   record's JSON through a unique temporary sibling and a rename; `Ok(true)`
//!   when this call created or healed the record, `Ok(false)` when the exact
//!   bytes already existed.
//! - `Prune::Fn(<Configuration>, <Clock>) -> Result<usize, String>`: removes
//!   abandoned temporary files older than one hour, then, when `Max_Bytes > 0`
//!   and the records exceed the budget, removes the oldest records until the
//!   total fits; returns the number of files removed. It holds the cache lock
//!   `<Directory>/cache.lock` while pruning; file ages and lock timing come
//!   from the injected `Hosted::Time::Clock`.
//! - `Clear::Fn(<Configuration>, <Clock>) -> Result<usize, String>`: removes
//!   every `*.json` record and `*.tmp` file below `<Directory>/records` under
//!   the same cache lock with the injected clock; returns the number of files
//!   removed.
//!
//! ## Limits
//!
//! - Record reads and writes are lock-free: records are immutable
//!   content-addressed JSON; an existing identical record is never replaced.
//! - Pruning and clearing are best effort per file and never fail the scan;
//!   lock refusal is reported to the caller, which treats it as a cache error.
//! - No fsync; a lost record only costs one recomputation.

pub mod Clear;

pub mod Path;

pub mod Prune;

pub mod Read;

pub mod Write;
