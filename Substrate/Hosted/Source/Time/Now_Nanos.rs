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
//! - Delegates to `System_Clock::Wall_Nanos_Now`, the single ambient wall read;
//!   inject `Clock` for deterministic tests.

/// Current wall-clock time in nanoseconds since the Unix epoch.
pub fn Fn() -> u128 { System_Clock::Wall_Nanos_Now() }

use super::System_Clock::System_Clock;
