//! # Hosted::Time::Clock: injectable wall-clock and monotonic-uptime readings
//!
//! ## Contract
//!
//! - `Wall_Millis`, `Wall_Nanos`, `Wall_Seconds` MUST report wall-clock time
//!   since the Unix epoch, or `0` when the clock is before the epoch. A wall
//!   clock may jump forwards or backwards when the operating system adjusts it.
//! - `Uptime` MUST report a monotonic duration since the clock's origin; it
//!   never moves backwards and is the only reading elapsed-time policies may
//!   use. `Uptime_Millis` is `Uptime` truncated to whole milliseconds.
//! - `System_Clock` reads the operating-system wall clock and a monotonic
//!   `Instant` anchor. `Manual_Clock` is the deterministic test double whose
//!   readings advance only through explicit calls.
//!
//! ## Limits
//!
//! - Timeout, retry and readiness policies receive `&dyn Clock` (or the
//!   monotonic milliseconds from `Clock::Uptime_Millis()`) instead of reading
//!   `SystemTime::now()` or `Instant::now()` themselves; a manual clock lets a
//!   test cross a deadline without sleeping.
//! - This trait reads time only. Timer scheduling and cancellation live in
//!   `Hosted::Time::Sleep::Fn`/`Cancellation` and `Hosted::Debounce::Timer::Timer`; there
//!   is no second scheduler.
//! - Blanket implementations forward `Arc<T>` so a shared clock can be passed
//!   as `&dyn Clock`.

/// Injectable clock: wall-clock epoch readings plus monotonic uptime.
pub trait Clock: Send + Sync {
	/// Whole milliseconds since the Unix epoch (wall-clock, may jump).
	fn Wall_Millis(&self) -> u64;

	/// Whole nanoseconds since the Unix epoch (wall-clock, may jump).
	fn Wall_Nanos(&self) -> u128;

	/// Monotonic duration since this clock's origin.
	fn Uptime(&self) -> Duration;

	/// Whole seconds since the Unix epoch (wall-clock, may jump).
	fn Wall_Seconds(&self) -> u64 { self.Wall_Millis() / 1000 }

	/// Monotonic uptime in whole milliseconds, the unit retry and timeout
	/// ledgers take.
	fn Uptime_Millis(&self) -> u64 { self.Uptime().as_millis() as u64 }

	/// Time left before a monotonic `Deadline` (zero once reached).
	fn Remaining(&self, Deadline: Duration) -> Duration {
		Deadline.saturating_sub(self.Uptime())
	}

	/// Whether a monotonic `Deadline` has been reached.
	fn Expired(&self, Deadline: Duration) -> bool { self.Uptime() >= Deadline }
}

impl<T: Clock + ?Sized> Clock for std::sync::Arc<T> {
	fn Wall_Millis(&self) -> u64 { (**self).Wall_Millis() }

	fn Wall_Nanos(&self) -> u128 { (**self).Wall_Nanos() }

	fn Uptime(&self) -> Duration { (**self).Uptime() }

	fn Wall_Seconds(&self) -> u64 { (**self).Wall_Seconds() }

	fn Uptime_Millis(&self) -> u64 { (**self).Uptime_Millis() }

	fn Remaining(&self, Deadline: Duration) -> Duration {
		(**self).Remaining(Deadline)
	}

	fn Expired(&self, Deadline: Duration) -> bool { (**self).Expired(Deadline) }
}

use std::time::Duration;
