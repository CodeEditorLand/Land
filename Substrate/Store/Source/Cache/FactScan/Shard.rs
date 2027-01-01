//! # LibraryStore::Cache::FactScan::Shard: upstream source-group shards of the fact-scan cache
//!
//! ## Contract
//!
//! - `Enum` is the closed set of upstream source-group shards (`Base`, `Editor`,
//!   `Platform`, `Workbench`, `Extensions`, `Server`, `Code`, `Other`);
//!   `Name()` is its lowercase directory name and `All::Fn()` returns every
//!   shard in fixed order.
//! - `Of::Relative(&str) -> Enum` derives the shard from one record's
//!   walk-relative path: the segment after `vs` selects Base, Editor, Platform,
//!   Workbench, Server or Code; a leading `extensions` segment selects
//!   Extensions; every other path (including the pathless index manifest and
//!   unknown/fixture paths) is Other.
//! - `Directory::Fn` is `<Configuration.Directory>/<shard.Name()>`; `Path::Fn`
//!   is `<Configuration.Directory>/<shard.Name()>/records.redb`;
//!   `Configuration::Fn` clones the caller configuration with that shard
//!   directory so every existing single-database owner (`Session`, `Compact`,
//!   `Prune`, `Clear`, `Garbage_Collect`) operates on one shard unchanged.
//! - `Session` owns one existing single-writer `Session::ShardSessionRow` per shard,
//!   routes `Read`/`Read_Raw` by `(Relative, Key)` and `Write` by
//!   `Record.Relative`, keeps per-shard advisory read-only fallback and exposes
//!   `Is_Writable`, `Flush`, `Prune` (proportional per-shard budget, total at
//!   most `Max_Bytes`), `Clear`, `Count`, `Keys` (merged sorted), `Remove` and
//!   `Collect_Garbage`/`Collect_Garbage_By_Shard` across shards.
//! - `Migrate::Fn` copies a legacy `<Configuration.Directory>/records.redb`
//!   database into the shards (decodable records by `Relative`, undecodable or
//!   foreign records into Other), flushes every shard and removes the legacy
//!   file; shard databases newly created by a failed copy/flush are rolled back
//!   while pre-existing shards and the legacy file stay for an idempotent retry;
//!   an absent legacy is untouched and the migration is idempotent. Rest's
//!   `Cache::Migration::Migrate`/`Verify` additionally repair per-shard index
//!   records and the manifest from valid legacy/shard expectations.
//! - `Prune::Fn`, `Clear::Fn`, `Garbage_Collect::Fn` are the stateless sharded
//!   leaves; each opens existing shards independently, isolates corrupt/locked/
//!   unopenable shards (recording `Shard::Metrics::Isolated`) while the other
//!   shards still run, compacts only the shards with removals or bloat through
//!   `Derived::Compact::Schedule::Fn(path, label, policy)` and never creates a
//!   database when neither legacy nor shard databases exist.
//! - `Compact::Fn`/`Compact::Shard::Fn` and `Report::Fn` expose per-shard
//!   compaction and its last scheduler verdict; record keys, record envelopes
//!   and the `Cache::FactScan` table name are unchanged.
//!
//! ## Limits
//!
//! - redb 5.0.1 has no per-table compaction; the shard database is the
//!   compaction granularity and each shard database still holds one
//!   `Cache::FactScan` table.
//! - The shard directory names are part of the cache layout; a record's shard
//!   is fixed by its `Relative` path, so changing `Of::Relative` would orphan
//!   records written under the old group (the cache is advisory and recomputes
//!   them).

pub mod All;

pub mod Clear;

pub mod Compact;

pub mod Configuration;

pub mod Directory;

#[path = "Shard/Enum.rs"]
mod Kind;

pub use Kind::FactScanShard;

pub mod Garbage_Collect;

pub mod Metrics;

pub mod Migrate;

pub mod Of;

pub mod Path;

pub mod Present;

pub mod Prune;

pub mod Report;

pub mod Session;
