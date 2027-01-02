//! # Hosted::Time::Now_Micros: current wall-clock epoch microseconds
//!
//! ## Contract
//!
//! - `Fn() -> u128` MUST return the current wall-clock time in whole
//!   microseconds since the Unix epoch, or `0` when the clock is pre-epoch.
//!
//! ## Limits
//!
//! - Truncates sub-microsecond precision; wall-clock, not monotonic.
//! - Delegates to `System_Clock::Wall_Micros_Now`, the single ambient wall
//!   read; inject `Clock` for deterministic tests.

/// Current wall-clock time in microseconds since the Unix epoch.
pub fn Fn() -> u128 { System_Clock::Wall_Micros_Now() }

use super::System_Clock::System_Clock;
