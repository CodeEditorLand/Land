//! # Hosted::Time::System_Clock: operating-system wall clock plus monotonic anchor
//!
//! ## Contract
//!
//! - `New()` captures one monotonic `Instant` anchor; `Uptime()` reports the
//!   monotonic duration elapsed since that anchor and never moves backwards.
//! - `Wall_Millis`, `Wall_Nanos`, `Wall_Seconds` read `System_Time_Now()` and
//!   fall back to `0` before the Unix epoch.
//! - The associated `Wall_*_Now` functions are the single ambient wall-clock
//!   read used by the legacy `Hosted::Time::Now_*` helpers.
//! - `System_Time_Now()` is the single ambient `SystemTime` read for owners
//!   that must hand a std timestamp to an external API (for example setting a
//!   file modification time); every `Wall_*` helper delegates to it.
//! - `Instant_Now()` is the single ambient monotonic `Instant` read for owners
//!   that must hand a std `Instant` to an external trait or cache API; prefer
//!   `New()`/`Uptime()` or an injected `Clock` for elapsed measurements.
//!
//! ## Limits
//!
//! - Wall readings follow operating-system clock adjustments; elapsed-time
//!   policies MUST use `Uptime` instead.
//! - The anchor starts when `System_Clock::New()` is called, not at process
//!   start.

/// System clock: real wall time and a monotonic anchor captured at
/// construction.
#[derive(Clone, Copy, Debug)]
pub struct System_Clock {
	/// Monotonic origin for `Uptime`.
	Anchor: Instant,
}

impl System_Clock {
	/// Creates a system clock whose uptime starts now.
	pub fn New() -> Self { Self { Anchor: Self::Instant_Now() } }

	/// Current host wall-clock timestamp.
	pub fn System_Time_Now() -> SystemTime { SystemTime::now() }

	/// Current monotonic host instant for owners that must hand a std
	/// `Instant` to an external trait or cache API; prefer `New()`/`Uptime()`
	/// or an injected `Clock` for elapsed measurements.
	pub fn Instant_Now() -> Instant { Instant::now() }

	/// Current wall-clock whole seconds since the Unix epoch.
	pub fn Wall_Seconds_Now() -> u64 {
		Self::System_Time_Now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs()
	}

	/// Current wall-clock whole milliseconds since the Unix epoch.
	pub fn Wall_Millis_Now() -> u64 { Unix_Millis::Fn(Self::System_Time_Now()) }

	/// Current wall-clock whole microseconds since the Unix epoch.
	pub fn Wall_Micros_Now() -> u128 {
		Self::System_Time_Now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_micros()
	}

	/// Current wall-clock whole nanoseconds since the Unix epoch.
	pub fn Wall_Nanos_Now() -> u128 { Unix_Nanos::Fn(Self::System_Time_Now()) }

	/// Whole wall-clock milliseconds since the Unix epoch.
	pub fn Wall_Millis(&self) -> u64 { Self::Wall_Millis_Now() }

	/// Whole wall-clock nanoseconds since the Unix epoch.
	pub fn Wall_Nanos(&self) -> u128 { Self::Wall_Nanos_Now() }

	/// Monotonic duration elapsed since this clock's anchor.
	pub fn Uptime(&self) -> Duration { self.Anchor.elapsed() }
}

impl Default for System_Clock {
	fn default() -> Self { Self::New() }
}

impl Clock for System_Clock {
	fn Wall_Millis(&self) -> u64 { System_Clock::Wall_Millis(self) }

	fn Wall_Nanos(&self) -> u128 { System_Clock::Wall_Nanos(self) }

	fn Uptime(&self) -> Duration { System_Clock::Uptime(self) }
}

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{Clock::Clock, Unix_Millis, Unix_Nanos};
