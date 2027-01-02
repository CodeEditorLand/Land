//! # Hosted::Cache: shared content-addressed skip-cache mechanics
//!
//! ## Contract
//!
//! - `Limits`: bounded lock-wait and cache-growth knobs shared by the Rest
//!   build cache and Eliminate emit cache. `From_Env(Prefix)` reads
//!   `{Prefix}_LOCK_MS`, `{Prefix}_LOCK_STALE_MS`, `{Prefix}_TEMP_GRACE_SECS`,
//!   `{Prefix}_REFRESH_SECS`, `{Prefix}_MAX_ENTRIES`, `{Prefix}_MAX_AGE_SECS`,
//!   `{Prefix}_MAX_BYTES` and `{Prefix}_TRACE`; malformed values keep defaults
//!   and zero disables the matching cap.
//! - `Lock`: token-checked advisory lock file; `Lock::Acquire` waits up to the
//!   caller's wait bound, steals a lock older than the stale threshold and
//!   removes its file on drop only while the file still carries its token.
//! - `Enabled::Fn`: true unless `LAND_REACTOR_BUILD` names a disabled value.
//! - `Clean::Fn`: lexically removes `.` and `..` components.
//! - `Collect_Sources::Fn`: collects `.rs` paths relative to a root, skipping
//!   `Test`/`Tests` directories, and refuses unreadable directories or entries
//!   as `Err` instead of returning a partial list.
//! - `Valid_Path::Fn`: whether a path fits on one TSV manifest line.
//! - `Sweep_Temps::Fn`: removes temp files with a prefix older than a grace.
//! - `Bounded::CacheBounded<Key, Value>`: the one process-local bounded
//!   least-recently-used memo (`New(Capacity)`, `Get`, `Put`, `Len`, `Clear`,
//!   `Capacity`) over `bbtree`; shared by the compiled Glob/Regex pattern
//!   caches and the derivation key memo.
//! - `Manager::Manager`: the one typed cache owner over these mechanics.
//!   `New(Root, Policy)` opens a root; `Write<T>(Key, Value)` atomically
//!   replaces an entry through a `.land-cache-*` sibling temp; `Read<T>(Key)`
//!   returns `Hit`, `Miss`, `Stale` or `Corrupt` after validating the schema,
//!   slot and full producer/source identity; `Read_Entry(Key)` returns the
//!   validated envelope; `Lease(Key)` takes an advisory slot lease;
//!   `Evict(Key)`, `Collect()`, `Collect_Keeping(Key)` and `Clear()` are the
//!   one guarded eviction/GC/clean API that refuses actively leased entries and
//!   counts refusals; `Refresh(Key)` re-stamps one matching entry's last-used
//!   time under the lock; `Entries()` lists every decodable entry for
//!   blob-reference collection; `Close_Session()` ends session retention;
//!   `Stats()` returns decision counters plus on-disk entries, bytes and
//!   leases.
//! - `Key::Key::Of(Namespace, Name, Producer_Digest, Source_Digest)` builds a
//!   validated namespaced key whose slot hashes namespace and name while the
//!   envelope records both digests; it remains the low-level primitive for
//!   tests and foreign keys. `Policy::CachePolicyRow` carries `Limits`,
//!   `Retention` (`Persistent` or `Session(ID)`) and `Lease_Ttl`.
//! - `Address::Address { Namespace, Name, Producer, Source }` is the one cache
//!   address: `Address::New` validates the four identity parts and
//!   `Address::Key` lowers them to the validated `Key`.
//! - `Family` is the one typed cache-key builder per cache family, preserving
//!   every existing key byte, namespace and schema: `Stage`
//!   (`land.stage-cache-producer/1` and `land.stage-cache-source/1` through
//!   `Digest::Parts`), `Scan_Parsed` (`collector-scan`, `<Kind>|<path>`,
//!   `land.scan.parsed/1`), `Scan_Directory` (`collector-scan`,
//!   `directory|<path>`, `land.scan.directory/1`), `Derivation_Key`
//!   (`derivation-key`, `land.derivation-key-cache/1`), `Derivation_Digest`
//!   (`derivation-digest`, `land.derivation-digest-cache/1`, path-text
//!   `Digest::Bytes` source), `Merkle_Node` (`provenance-merkle`,
//!   `land.provenance-merkle-node/1`), `Eliminate_Emit`, `Build_Bundle_Marker`,
//!   `Build_Frontend_Marker` and `Performance_Store` (`Digest::Text`
//!   producer/source tags). First-party key builders live there instead of
//!   repeating namespaces, schemas and digests.
//! - `Entry::Entry`: `land.cache-entry/1` envelope (`Schema`, identity,
//!   `Session`, `Updated` milliseconds, typed `Payload`).
//! - `Lease::{Acquire, Active, Sweep, Count}`: advisory per-slot lease files.
//! - `Stats::{Counters, Snapshot}`: atomic decision counters and plain snapshot
//!   with a tab-free `Line`.
//! - `Shared::Root(Root)`: the one worktree-independent shared cache base
//!   (`<main-workspace>/Target/build-reactor`, overridden by
//!   `LAND_SHARED_CACHE`) that every Land cache resolves its default root
//!   under, so worktrees and agents of one checkout reuse the same entries.
//! - `Layout`: the one shared cache root and child scheme: typed `Kind`
//!   families with their child `Directory`, fixed `Namespace`, `Limits_Prefix`
//!   and `Override_Env`; `Directory(Root, Kind)` and `Resolve(Root, Kind)`
//!   return the shared default and the override-resolved family directory;
//!   `Limits(Kind)`/`Knob(Kind, Suffix)` read family limits through the one
//!   prefix owner and `All()` lists every family in stable order. Fact keeps
//!   its own `LAND_FACT_CACHE_*` resolver and Registry its legacy
//!   `LAND_REACTOR_REGISTRY_*` adapter as documented exceptions.
//! - `Object`: the one content-addressed object store (`objects/` output bytes,
//!   `trees/` directory manifests): verified `Store`/`Read`, healing corrupt
//!   objects, and `Sweep`/`Sweep_Trees` removing unreferenced canonical files
//!   and stale atomic-write temp files older than a grace.
//! - `Collect::Run(Manager, Options) -> Report`: the one bounded eviction, GC
//!   and orphan sweep pass shared by every cache family: dead-row eviction,
//!   manager age/count/corrupt/temp collection, referenced-content byte cap
//!   eviction (oldest first, leases and `Keep` respected), object/tree sweep
//!   and shared metadata update; `Report` exposes evicted, expired, corrupt,
//!   temp, object and referenced-byte accounting.
//! - `Usage::Scan(Root)`: shared on-disk size accounting (entries, objects,
//!   trees, leases, other files and total bytes); `Metadata::{Read, Write,
//!   Record}` persists the shared `land.cache-metadata/1` summary (label, last
//!   collection time/count, sizes and last removals) as tab-separated text
//!   directly below the root.
//! - `Metrics::{Counters, Snapshot}`: the one process-local decision counter
//!   set shared by cache consumers (`Hit`, `Miss`, `Repair`, `Skip`, `Write`,
//!   `Observe_Corrupt`, `Observe_Corrupt_Removed`, `Observe_Expired`,
//!   `Refused_Lease`, `Refused_Lock`, `Pruned`, compaction/GC/migration/shard
//!   counters, `Snapshot`/`Load`, tab-free `Line`); `Shared()`/`Shared_Arc()`
//!   expose the one process-global instance that consumers,
//!   `Hosted::Stage::Cache` and the Store compaction/fact-shard owners record
//!   into, while tests may use a fresh `Counters` instance for isolation.
//!
//! ## Limits
//!
//! - Content-addressed files live under one `objects/` (and `trees/`) directory
//!   per cache root owned through `Object`; the manager owns record identity,
//!   atomic writes, leases, retention, guarded eviction/GC and stats, `Collect`
//!   owns referenced-content eviction and orphan sweeping, and `Usage`/
//!   `Metadata` own size accounting and the persisted summary.

#[path = "Cache/Limits.rs"]
mod Limits_Impl;

pub use Limits_Impl::Limits;

#[path = "Cache/Lock.rs"]
mod Lock_Impl;

pub use Lock_Impl::Lock;

pub mod Address;

pub mod Bounded;

pub mod Clean;

pub mod Collect;

pub mod Collect_Sources;

pub mod Enabled;

pub mod Entry;

pub mod Family;

pub mod Key;

pub mod Layout;

pub mod Lease;

pub mod Manager;

pub mod Metadata;

pub mod Metrics;

pub mod Object;

pub mod Policy;

pub mod Stats;

pub mod Sweep_Temps;

pub mod Usage;

pub mod Valid_Path;

pub mod Shared;
