//! # Hosted::Time::Manual_Clock: deterministic test clock with explicit advancement
//!
//! ## Contract
//!
//! - `New(Wall_Millis)` starts at that wall-clock epoch millisecond with uptime
//!   at zero; `Default` starts at wall `0` and uptime `0`.
//! - `Advance(Amount)` adds `Amount` to both wall time and monotonic uptime.
//! - `Set_Wall_Millis(Wall_Millis)` moves only the wall clock; uptime is left
//!   untouched so tests can prove a backward wall jump does not shorten a
//!   timeout or debounce deadline.
//! - `Wall_Millis`, `Wall_Nanos`, `Uptime` and `Uptime_Millis` report the
//!   current manual readings; nothing reads the operating-system clock.
//!
//! ## Limits
//!
//! - Advancing is synchronous and calls no callbacks; async timers awaiting
//!   `Hosted::Time::Sleep::Fn` with a real Tokio runtime are not driven by this
//!   clock. Manual time drives synchronous policy arithmetic, deadline checks
//!   and formatting tests.

/// Deterministic clock advanced only by explicit calls.
#[derive(Debug)]
pub struct Manual_Clock {
	/// Guarded wall and monotonic readings.
	State: Mutex<State>,
}

/// Mutable readings owned by a `Manual_Clock`.
#[derive(Debug)]
struct State {
	/// Wall-clock duration since the Unix epoch.
	Wall: Duration,

	/// Monotonic duration since the clock's origin.
	Uptime: Duration,
}

impl Manual_Clock {
	/// Creates a manual clock at `Wall_Millis` with zero uptime.
	pub fn New(Wall_Millis: u64) -> Self {
		Self {
			State: Mutex::new(State {
				Wall: Duration::from_millis(Wall_Millis),
				Uptime: Duration::ZERO,
			}),
		}
	}

	/// Advances wall time and monotonic uptime by `Amount`.
	pub fn Advance(&self, Amount: Duration) {
		let mut State = self.Lock();

		State.Wall = State.Wall.saturating_add(Amount);

		State.Uptime = State.Uptime.saturating_add(Amount);
	}

	/// Advances both readings by `Millis` whole milliseconds.
	pub fn Advance_Millis(&self, Millis: u64) {
		self.Advance(Duration::from_millis(Millis));
	}

	/// Moves only the wall clock; monotonic uptime is unchanged.
	pub fn Set_Wall_Millis(&self, Wall_Millis: u64) {
		self.Lock().Wall = Duration::from_millis(Wall_Millis);
	}

	/// Whole wall-clock milliseconds since the Unix epoch.
	pub fn Wall_Millis(&self) -> u64 { self.Lock().Wall.as_millis() as u64 }

	/// Whole wall-clock nanoseconds since the Unix epoch.
	pub fn Wall_Nanos(&self) -> u128 { self.Lock().Wall.as_nanos() }

	/// Whole wall-clock seconds since the Unix epoch.
	pub fn Wall_Seconds(&self) -> u64 { self.Lock().Wall.as_secs() }

	/// Monotonic duration since this clock's origin.
	pub fn Uptime(&self) -> Duration { self.Lock().Uptime }

	/// Monotonic uptime in whole milliseconds.
	pub fn Uptime_Millis(&self) -> u64 { self.Lock().Uptime.as_millis() as u64 }

	/// Locks the state, recovering from a poisoned mutex.
	fn Lock(&self) -> MutexGuard<'_, State> {
		self.State.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
	}
}

impl Default for Manual_Clock {
	fn default() -> Self { Self::New(0) }
}

impl Clock for Manual_Clock {
	fn Wall_Millis(&self) -> u64 { Manual_Clock::Wall_Millis(self) }

	fn Wall_Nanos(&self) -> u128 { Manual_Clock::Wall_Nanos(self) }

	fn Uptime(&self) -> Duration { Manual_Clock::Uptime(self) }

	fn Wall_Seconds(&self) -> u64 { Manual_Clock::Wall_Seconds(self) }

	fn Uptime_Millis(&self) -> u64 { Manual_Clock::Uptime_Millis(self) }
}

use std::{
	sync::{Mutex, MutexGuard},
	time::Duration,
};

use super::Clock::Clock;
