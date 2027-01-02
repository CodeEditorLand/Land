//! # Hosted::Time::Now_Millis: current wall-clock epoch milliseconds
//!
//! ## Contract
//!
//! - `Fn() -> u64` MUST return the current wall-clock time in whole
//!   milliseconds since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-millisecond precision; wall-clock, not monotonic.
//! - Delegates to `System_Clock::Wall_Millis_Now`, the single ambient wall
//!   read; inject `Clock` for deterministic tests.

/// Current wall-clock time in milliseconds since the Unix epoch.
pub fn Fn() -> u64 { System_Clock::Wall_Millis_Now() }

use super::System_Clock::System_Clock;
