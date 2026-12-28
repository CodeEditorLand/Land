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
//!   `Test`/`Tests` directories.
//! - `Valid_Path::Fn`: whether a path fits on one TSV manifest line.
//! - `Sweep_Temps::Fn`: removes temp files with a prefix older than a grace.
//!
//! ## Limits
//!
//! - File layout, manifest rows, keys and eviction policy stay with the cache
//!   owner; this module owns only the shared filesystem/lock mechanics.

#[path = "Cache/Limits.rs"]
mod Limits_Impl;

pub use Limits_Impl::Limits;

#[path = "Cache/Lock.rs"]
mod Lock_Impl;

pub use Lock_Impl::Lock;

pub mod Clean;

pub mod Collect_Sources;

pub mod Enabled;

pub mod Sweep_Temps;

pub mod Valid_Path;
