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
//!   envelope records both digests. `Policy::Struct` carries `Limits`,
//!   `Retention` (`Persistent` or `Session(ID)`) and `Lease_Ttl`.
//! - `Entry::Entry`: `land.cache-entry/1` envelope (`Schema`, identity,
//!   `Session`, `Updated` milliseconds, typed `Payload`).
//! - `Lease::{Acquire, Active, Sweep, Count}`: advisory per-slot lease files.
//! - `Stats::{Counters, Snapshot}`: atomic decision counters and plain snapshot
//!   with a tab-free `Line`.
//! - `Shared::Root(Root)`: the one worktree-independent shared cache base
//!   (`<main-workspace>/Target/build-reactor`, overridden by
//!   `LAND_SHARED_CACHE`) that every Land cache resolves its default root
//!   under, so worktrees and agents of one checkout reuse the same entries.
//!
//! ## Limits
//!
//! - Content-addressed blob files (`objects/`, `blobs/`) stay consumer-owned
//!   beside the manager entries; the manager owns record identity, atomic
//!   writes, leases, retention, guarded eviction/GC and stats, and consumers
//!   use `Entries()` to decide which blobs are still referenced.

#[path = "Cache/Limits.rs"]
mod Limits_Impl;

pub use Limits_Impl::Limits;

#[path = "Cache/Lock.rs"]
mod Lock_Impl;

pub use Lock_Impl::Lock;

pub mod Clean;

pub mod Collect_Sources;

pub mod Enabled;

pub mod Entry;

pub mod Key;

pub mod Lease;

pub mod Manager;

pub mod Policy;

pub mod Stats;

pub mod Sweep_Temps;

pub mod Valid_Path;

pub mod Shared;
