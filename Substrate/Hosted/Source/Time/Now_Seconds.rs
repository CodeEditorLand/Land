//! # Hosted::Time::Now_Seconds: current wall-clock epoch seconds
//!
//! ## Contract
//!
//! - `Fn() -> u64` MUST return the current wall-clock time in whole seconds
//!   since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-second precision; wall-clock, not monotonic.
//! - Delegates to `System_Clock::Wall_Seconds_Now`, the single ambient wall
//!   read; inject `Clock` for deterministic tests.

/// Current wall-clock time in seconds since the Unix epoch.
pub fn Fn() -> u64 { System_Clock::Wall_Seconds_Now() }

use super::System_Clock::System_Clock;
