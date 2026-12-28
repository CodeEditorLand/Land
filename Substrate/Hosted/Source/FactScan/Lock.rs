//! # Hosted::FactScan::Lock: cross-process cache ownership
//!
//! ## Contract
//!
//! - `Exclusive::Fn(Path, Wait, Stale, Cancel, Clock) -> Result<Guard,
//!   String>`: creates `Path` with `create_new` and writes `pid=<pid> at=<unix
//!   seconds>` from `Clock::Wall_Seconds`; an existing lock younger than
//!   `Stale` is waited on up to `Wait` (monotonic `Clock::Uptime`), an existing
//!   lock older than `Stale` (wall reading against the file modification time)
//!   is removed and retried, and `Cancel` stops the wait cooperatively.
//! - `Guard` is the ownership token: dropping it removes the lock file.
//! - `MUST` remove the lock file on drop and `MUST NOT` leave a half-created
//!   lock on failure.
//!
//! ## Limits
//!
//! - Advisory only: external writers that ignore the lock are not blocked.
//! - A lock taken over after `Stale` may have its drop remove a newer holder's
//!   file; callers should choose a stale threshold well above their work.

pub mod Exclusive;
