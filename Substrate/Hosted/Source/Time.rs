//! # Hosted::Time: wall-clock readings, injectable clocks, cancellable sleep and timestamp formatting
//!
//! ## Contract
//!
//! - `Now_Seconds::Fn() -> u64`, `Now_Millis::Fn() -> u64`, `Now_Micros::Fn()
//!   -> u128` and `Now_Nanos::Fn() -> u128` MUST return the current wall-clock
//!   time since the Unix epoch in that unit, or `0` when the clock is before
//!   the epoch.
//! - `Unix_Millis::Fn(<SystemTime>) -> u64` and `Unix_Nanos::Fn(<SystemTime>)
//!   -> u128` MUST convert an existing timestamp with the same fallback.
//! - `Clock`: injectable time source separating wall-clock readings
//!   (`Wall_Millis`, `Wall_Nanos`, `Wall_Seconds`) from monotonic `Uptime`;
//!   `Remaining`/`Expired` measure a monotonic deadline without reading the
//!   host clock. `System_Clock` is the real clock; `Manual_Clock` is the
//!   deterministic test clock advanced only by `Advance`/`Set_Wall_Millis`.
//! - `Cancellation`: cloneable cooperative cancellation token with `Cancel`,
//!   `Is_Cancelled`, `Cancelled().await` and `Child`. `Sleep(Delay,
//!   &Cancellation) -> Sleep_Outcome` is the cancellable Tokio sleep helper
//!   returning `Elapsed` or `Cancelled`.
//! - `Format::UTC_Millis`, `Format::Local_Millis(Millis, Offset_Minutes)` and
//!   `Format::Offset_Text` render canonical RFC 3339 timestamps for UTC or an
//!   explicit fixed UTC offset.
//! - Timeout/retry/readiness policies take a `&dyn Clock` (or its
//!   `Uptime_Millis()`) instead of reading the host clock directly; debounce
//!   scheduling stays in `Hosted::Debounce::{Coalescer, Timer}`.
//!
//! ## Limits
//!
//! - Wall-clock, not monotonic; a clock adjustment moves readings backwards or
//!   forwards. `Now_Millis` truncates `u128` milliseconds to `u64` (safe until
//!   year 584,942,417); `Now_Micros`/`Now_Nanos` keep `u128`.
//! - For elapsed durations use `Clock::Uptime` (or `Instant::elapsed()` at the
//!   caller) rather than wall readings.
//! - `Cancellation`/`Sleep` are native-only (Tokio runtime dependency);
//!   `Clock`, `Manual_Clock`, `System_Clock` and `Format` are portable.
//! - `Format::Local_Millis` takes an explicit fixed offset; it does not read
//!   the host timezone or daylight-saving rules.

pub mod Now_Seconds;

pub mod Now_Millis;

pub mod Now_Micros;

pub mod Now_Nanos;

pub mod Unix_Millis;

pub mod Unix_Nanos;

#[path = "Time/Clock.rs"]
mod Clock_Impl;

pub use Clock_Impl::Clock;

#[path = "Time/System_Clock.rs"]
mod System_Clock_Impl;

pub use System_Clock_Impl::System_Clock;

#[path = "Time/Manual_Clock.rs"]
mod Manual_Clock_Impl;

pub use Manual_Clock_Impl::Manual_Clock;

pub mod Format;

#[cfg(not(target_family = "wasm"))]
#[path = "Time/Cancellation.rs"]
mod Cancellation_Impl;

#[cfg(not(target_family = "wasm"))]
pub use Cancellation_Impl::Cancellation;

#[cfg(not(target_family = "wasm"))]
#[path = "Time/Sleep.rs"]
mod Sleep_Impl;

#[cfg(not(target_family = "wasm"))]
pub use Sleep_Impl::Fn as Sleep;
#[cfg(not(target_family = "wasm"))]
pub use Sleep_Impl::Outcome as Sleep_Outcome;
