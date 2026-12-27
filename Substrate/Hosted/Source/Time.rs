//! # Hosted::Time: wall-clock epoch readings with one pre-epoch fallback
//!
//! ## Contract
//!
//! - `Now_Seconds::Fn() -> u64`, `Now_Millis::Fn() -> u64`, `Now_Micros::Fn()
//!   -> u128` and `Now_Nanos::Fn() -> u128` MUST return the current wall-clock
//!   time since the Unix epoch in that unit, or `0` when the clock is before
//!   the epoch.
//! - `Unix_Millis::Fn(<SystemTime>) -> u64` and `Unix_Nanos::Fn(<SystemTime>)
//!   -> u128` MUST convert an existing timestamp with the same fallback.
//!
//! ## Limits
//!
//! - Wall-clock, not monotonic; a clock adjustment moves readings backwards or
//!   forwards. `Now_Millis` truncates `u128` milliseconds to `u64` (safe until
//!   year 584,942,417); `Now_Micros`/`Now_Nanos` keep `u128`.
//! - For elapsed durations keep `Instant::elapsed()` at the caller.

pub mod Now_Seconds;

pub mod Now_Millis;

pub mod Now_Micros;

pub mod Now_Nanos;

pub mod Unix_Millis;

pub mod Unix_Nanos;
