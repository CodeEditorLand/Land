//! # Hosted::Watch::Adapter: the event-driven callback adapter
//!
//! ## Contract
//!
//! - `New(Debounce::Options::Options, Deliver)` / `With_Clock(Debounce::Options::Options, Clock,
//!   Deliver)`: one session plus the callback invoked for every ready event.
//! - `Notify(Event)`: forwards to `Session::Submit`; returns its outcome
//!   (`Accepted`, `Coalesced`, `Ignored`, `Full`, `Closed`).
//! - `Drain(Generation)`: ticks the session and invokes `Deliver(Event)` once
//!   per ready event in ascending path order; returns the tick outcome.
//! - `Flush()`: drains every pending event through `Deliver` and returns the
//!   delivered count.
//! - `Dispose()`: closes the session; later `Notify`/`Drain` are closed and the
//!   callback is never invoked again.
//! - `Arm_After`, `Delivered`, `Session`: read-only views.
//!
//! ## Limits
//!
//! - The callback runs on the caller's thread inside `Drain`/`Flush`; it must
//!   not call back into the adapter. Slow callbacks exert backpressure through
//!   the bounded session capacity (drop-newest `Full`).

use std::sync::Arc;

use super::{Event::Event, Session::Session, Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome};
use crate::{
	Debounce::{Arm::Arm, Dispose_Outcome::Dispose_Outcome, Options::Options},
	Time::Clock::Clock,
};

/// Event-driven callback adapter over one `Session`.
pub struct Adapter<Deliver>
where
	Deliver: FnMut(Event), {
	/// The debounced, skip-filtered session.
	Session: Session,

	/// Callback invoked for every ready event.
	Deliver: Deliver,

	/// Events handed to `Deliver`.
	Delivered: u64,
}

impl<Deliver> Adapter<Deliver>
where
	Deliver: FnMut(Event),
{
	/// Builds an adapter with an open session.
	pub fn New(Options: Options, Deliver: Deliver) -> Self {
		Self { Session: Session::New(Options), Deliver, Delivered: 0 }
	}

	/// Builds an adapter whose session reads an injected clock.
	pub fn With_Clock(
		Options: Options,

		Clock: Arc<dyn Clock>,

		Deliver: Deliver,
	) -> Self {
		Self {
			Session: Session::With_Clock(Options, Clock),

			Deliver,

			Delivered: 0,
		}
	}

	/// Submits one event; ignored, coalesced, full and closed outcomes pass
	/// through unchanged.
	pub fn Notify(&mut self, Event: Event) -> Submit_Outcome {
		self.Session.Submit(Event)
	}

	/// The earliest remaining delay and its generation, or `None`.
	pub fn Arm_After(&self) -> Option<Arm> { self.Session.Arm_After() }

	/// Ticks the session and delivers every ready event to the callback.
	pub fn Drain(&mut self, Generation: u64) -> Tick_Outcome {
		let Outcome = self.Session.Tick(Generation);

		if let Tick_Outcome::Ready { Events } = &Outcome {
			for Each in Events {
				(self.Deliver)(Each.clone());

				self.Delivered = self.Delivered.saturating_add(1);
			}
		}

		Outcome
	}

	/// Drains every pending event through the callback and returns how many
	/// were delivered.
	pub fn Flush(&mut self) -> usize {
		let Events = self.Session.Flush();

		let Count = Events.len();

		for Each in Events {
			(self.Deliver)(Each);
		}

		self.Delivered = self.Delivered.saturating_add(Count as u64);

		Count
	}

	/// Permanently closes the session; the callback is not invoked again.
	pub fn Dispose(&mut self) -> Dispose_Outcome { self.Session.Dispose() }

	/// Events handed to the callback so far.
	pub fn Delivered(&self) -> u64 { self.Delivered }

	/// Read-only view of the underlying session.
	pub fn Session(&self) -> &Session { &self.Session }
}
