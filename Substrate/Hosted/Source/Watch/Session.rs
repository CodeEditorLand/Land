//! # Hosted::Watch::Session: one debounced, skip-filtered watch scope
//!
//! ## Contract
//!
//! - `New(Debounce::Options::Options)` / `With_Clock(Debounce::Options::Options, Clock)`: open,
//!   empty session over the shared coalescer, over the system clock or an
//!   injected `Hosted::Time::Clock::Clock`.
//! - `Submit(Event)`: ignored paths return `Ignored` without consuming
//!   capacity; otherwise delegates to the coalescer (latest kind per path,
//!   sliding deadline, bounded capacity with drop-newest `Full`).
//! - `Arm_After()`, `Tick(Generation)`, `Flush()`: expose the coalescer's
//!   generation-checked timer contract as `Event` batches.
//! - `Dispose()`: permanently closes the session and discards pending events.
//! - `Pending`, `Generation`, `Is_Closed`, `Stats`, `Filtered`: read-only
//!   views.
//!
//! ## Limits
//!
//! - No timer task: deadlines use the injected clock's monotonic uptime and the
//!   caller arms `Hosted::Debounce::Timer::Timer`.

use std::{path::PathBuf, sync::Arc};

use super::{Event::Event, Ignore, Kind::Kind, Submit_Outcome::Submit_Outcome, Tick_Outcome::Tick_Outcome};
use crate::{
	Debounce::{
		Arm::Arm,
		Coalescer::Coalescer,
		Dispose_Outcome::Dispose_Outcome,
		Options::Options,
		Stats::Stats,
		Submit_Outcome::Submit_Outcome as Coalescer_Outcome,
		Tick_Outcome::Tick_Outcome as Coalescer_Tick,
	},
	Time::{Clock::Clock, System_Clock::System_Clock},
};

/// One debounced watch scope with the shared skip predicate applied.
pub struct Session {
	/// Bounded pending map keyed by path.
	Pending: Coalescer<PathBuf, Kind>,

	/// Events dropped by the skip predicate.
	Filtered: u64,
}

impl Session {
	/// Builds an open, empty session.
	pub fn New(Options: Options) -> Self {
		Self::With_Clock(Options, Arc::new(System_Clock::New()))
	}

	/// Builds an open, empty session over an injected clock.
	pub fn With_Clock(Options: Options, Clock: Arc<dyn Clock>) -> Self {
		Self { Pending: Coalescer::With_Clock(Options, Clock), Filtered: 0 }
	}

	/// Submits one event at the clock's uptime.
	pub fn Submit(&mut self, Event: Event) -> Submit_Outcome {
		if Ignore::Default(&Event.Path) {
			self.Filtered = self.Filtered.saturating_add(1);

			return Submit_Outcome::Ignored;
		}

		match self.Pending.Submit(Event.Path, Event.Kind) {
			Coalescer_Outcome::Accepted => Submit_Outcome::Accepted,

			Coalescer_Outcome::Coalesced => Submit_Outcome::Coalesced,

			Coalescer_Outcome::Full => Submit_Outcome::Full,

			Coalescer_Outcome::Closed => Submit_Outcome::Closed,
		}
	}

	/// The earliest remaining delay and its generation, or `None`.
	pub fn Arm_After(&self) -> Option<Arm> { self.Pending.Arm_After() }

	/// Advances the generation and returns aged events, or `Pending`/`Stale`/
	/// `Closed`.
	pub fn Tick(&mut self, Generation: u64) -> Tick_Outcome {
		match self.Pending.Tick(Generation) {
			Coalescer_Tick::Ready { Entries } => {
				Tick_Outcome::Ready {
					Events: Entries
						.into_iter()
						.map(|(Path, Kind)| Event { Path, Kind })
						.collect(),
				}
			},

			Coalescer_Tick::Pending => Tick_Outcome::Pending,

			Coalescer_Tick::Stale => Tick_Outcome::Stale,

			Coalescer_Tick::Closed => Tick_Outcome::Closed,
		}
	}

	/// Drains every pending event in ascending path order.
	pub fn Flush(&mut self) -> Vec<Event> {
		self.Pending
			.Flush()
			.into_iter()
			.map(|(Path, Kind)| Event { Path, Kind })
			.collect()
	}

	/// Permanently closes the session and discards pending events.
	pub fn Dispose(&mut self) -> Dispose_Outcome { self.Pending.Dispose() }

	/// Number of pending paths.
	pub fn Pending(&self) -> usize { self.Pending.Pending() }

	/// The current timer generation.
	pub fn Generation(&self) -> u64 { self.Pending.Generation() }

	/// Whether the session has been disposed.
	pub fn Is_Closed(&self) -> bool { self.Pending.Is_Closed() }

	/// The underlying coalescer counters.
	pub fn Stats(&self) -> Stats { self.Pending.Stats() }

	/// Events dropped by the skip predicate.
	pub fn Filtered(&self) -> u64 { self.Filtered }
}
