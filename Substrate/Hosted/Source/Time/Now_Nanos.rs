//! # Hosted::Time::Now_Nanos: current wall-clock epoch nanoseconds
//!
//! ## Contract
//!
//! - `Fn() -> u128` MUST return the current wall-clock time in whole
//!   nanoseconds since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-nanosecond precision; wall-clock, not monotonic.

/// Current wall-clock time in nanoseconds since the Unix epoch.
pub fn Fn() -> u128 { super::Unix_Nanos::Fn(std::time::SystemTime::now()) }
