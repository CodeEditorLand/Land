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
//!   `Unix_Millis::Checked` / `Unix_Nanos::Checked` return `None` before the
//!   epoch so a caller with its own fallback can distinguish the two cases
//!   while the conversion still lives here.
//! - `Clock::Clock`: injectable time source separating wall-clock readings
//!   (`Wall_Millis`, `Wall_Nanos`, `Wall_Seconds`) from monotonic `Uptime`;
//!   `Remaining`/`Expired` measure a monotonic deadline without reading the
//!   host clock. `System_Clock::System_Clock` is the real clock;
//!   `Manual_Clock::Manual_Clock` is the deterministic test clock advanced only
//!   by `Advance`/`Set_Wall_Millis`.
//!   `System_Clock::System_Clock::System_Time_Now()` is the single ambient
//!   `SystemTime` read for owners that must hand a std timestamp to an external
//!   API, and `System_Clock::System_Clock::Instant_Now()` is the single ambient
//!   `Instant` read for owners that must hand a std monotonic instant to an
//!   external API.
//! - `Scope::Scope`: one typed cancellation/disposal scope tree with
//!   parent/child nesting, monotonic deadlines measured on the injected
//!   `Clock::Clock`, typed `Scope::Reason` values, exactly-once
//!   `Scope::Cleanup_Guard` cleanups and propagation to every descendant:
//!   `Cancel`, `Cancel_With`, `Is_Cancelled`, `Wait`, `Cancelled().await` and
//!   `Child`. `Sleep::Fn(Delay, &Scope::Scope) -> Sleep::Outcome` is the
//!   cancellable Tokio sleep helper returning `Elapsed` or `Cancelled`.
//! - `Format::UTC_Millis`, `Format::Local_Millis(Millis, Offset_Minutes)` and
//!   `Format::Offset_Text` render canonical RFC 3339 timestamps for UTC or an
//!   explicit fixed UTC offset.
//! - Timeout/retry/readiness policies take a `&dyn Clock` (or its
//!   `Uptime_Millis()`) instead of reading the host clock directly; debounce
//!   scheduling stays in `Hosted::Debounce::{Coalescer::Coalescer, Timer::Timer}`.
//!
//! ## Limits
//!
//! - Wall-clock, not monotonic; a clock adjustment moves readings backwards or
//!   forwards. `Now_Millis` truncates `u128` milliseconds to `u64` (safe until
//!   year 584,942,417); `Now_Micros`/`Now_Nanos` keep `u128`.
//! - For elapsed durations use `Clock::Clock::Uptime` (or a
//!   `System_Clock::System_Clock` instance's `Uptime`) rather than wall readings.
//! - `Scope::Scope`/`Sleep::Fn` are native-only (Tokio runtime dependency);
//!   `Clock::Clock`, `Manual_Clock::Manual_Clock`,
//!   `System_Clock::System_Clock` and `Format` are portable.
//! - `Format::Local_Millis` takes an explicit fixed offset; it does not read
//!   the host timezone or daylight-saving rules.

pub mod Now_Seconds;

pub mod Now_Millis;

pub mod Now_Micros;

pub mod Now_Nanos;

pub mod Unix_Millis;

pub mod Unix_Nanos;

pub mod Clock;

pub mod System_Clock;

pub mod Manual_Clock;

pub mod Format;

#[cfg(not(target_family = "wasm"))]
pub mod Scope;

#[cfg(not(target_family = "wasm"))]
pub mod Sleep;
