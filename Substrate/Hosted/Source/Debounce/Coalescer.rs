//! # Hosted::Debounce::Coalescer::Coalescer: bounded latest-value pending map with generations
//!
//! ## Contract
//!
//! - `New(Options)`: an open, empty coalescer at generation `0` over a fresh
//!   `Hosted::Time::System_Clock::System_Clock`; `With_Clock(Options, Clock)` is the same
//!   over an injected `Hosted::Time::Clock::Clock` (tests pass `Arc<Manual_Clock>`).
//! - `Submit(Key, Value) -> Submit_Outcome`: inserts a new key (deadline
//!   `Uptime() + Delay`) while under capacity, or replaces an existing key's
//!   value and deadline (latest value wins, counted coalesced). Refuses a new
//!   key at capacity as `Full` and anything after dispose as `Closed`.
//! - `Submit_At(Key, Value, At) -> Submit_Outcome`: the same insertion measured
//!   from an explicit monotonic uptime reading; owners that restore
//!   already-aged entries after an admission refusal pass `Uptime()` (or
//!   `Uptime() - Delay` for an entry that is due now).
//! - `Arm_After() -> Option<Arm>`: earliest remaining delay and the generation
//!   to carry, or `None` when empty or closed.
//! - `Tick(Generation) -> Tick_Outcome`: rejects a generation mismatch as
//!   `Stale`; on a match advances the generation and returns every entry with
//!   `Deadline <= Uptime()` as `Ready` in ascending key order, or `Pending`
//!   when none is ready. `Closed` after dispose.
//! - `Flush() -> Vec<(Key, Value)>`: drains every pending entry in ascending
//!   key order and advances the generation so older ticks are stale; empty when
//!   closed or already empty.
//! - `Dispose() -> Dispose_Outcome`: closes permanently, advances the
//!   generation, clears and counts pending entries.
//! - `Get(&Key) -> Option<&Value>`: read-only view of a pending value so an
//!   owner that merges values (for example maximum change kind) can fold the
//!   previous value into the next `Submit` without a second pending map.
//! - `Stats()`, `Pending()`, `Generation()`, `Is_Closed()`, `Uptime()`,
//!   `Clock()`: read-only views.
//!
//! ## Limits
//!
//! - No timer task: the caller owns `Hosted::Debounce::Timer::Timer`. Deadlines are
//!   monotonic `Clock::Uptime()` readings from the injected clock, so a
//!   wall-clock jump never moves them.
//! - Values are replaced, not merged; keys are ordered (`Ord`), not hashed.
//! - All counters saturate; deadlines that overflow `Duration` fall back to
//!   `Now` (ready immediately).

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use super::{
	Arm::Arm,
	Dispose_Outcome::Dispose_Outcome,
	Options::Options,
	Stats::Stats as Statistics,
	Submit_Outcome::Submit_Outcome,
	Tick_Outcome::Tick_Outcome,
};
use crate::Time::{Clock::Clock, System_Clock::System_Clock};

/// One pending key: latest value, its sliding deadline and coalesce count.
struct Entry<Value> {
	/// Latest submitted value.
	Value: Value,

	/// When this entry becomes ready, as a monotonic clock uptime reading.
	Deadline: Duration,

	/// How many later submissions replaced this entry's value.
	Superseded: u64,
}

/// Single owner of bounded latest-value pending work.
pub struct Coalescer<Key, Value> {
	/// Delay and capacity.
	Options: Options,

	/// Injected monotonic and wall clock.
	Clock: Arc<dyn Clock>,

	/// Pending entries in ascending key order.
	Entries: BBTreeMap<Key, Entry<Value>>,

	/// Generation the next accepted tick must carry.
	Generation: u64,

	/// Permanent closed flag set by `Dispose`.
	Closed: bool,

	/// Cumulative counters and mirrored gauges.
	Counters: Statistics,
}

impl<Key, Value> Coalescer<Key, Value>
where
	Key: Ord + Clone,
{
	/// Creates an open, empty coalescer.
	pub fn New(Options: Options) -> Self {
		Self::With_Clock(Options, Arc::new(System_Clock::New()))
	}

	/// Creates an open, empty coalescer over an injected clock.
	pub fn With_Clock(Options: Options, Clock: Arc<dyn Clock>) -> Self {
		Self {
			Options,

			Clock,

			Entries: BBTreeMap::new(),

			Generation: 0,

			Closed: false,

			Counters: Statistics::default(),
		}
	}

	/// Submits the latest value for `Key` observed at the clock's uptime.
	pub fn Submit(&mut self, Key: Key, Value: Value) -> Submit_Outcome {
		self.Submit_At(Key, Value, self.Clock.Uptime())
	}

	/// Submits the latest value for `Key` measured from an explicit uptime.
	pub fn Submit_At(
		&mut self,

		Key: Key,

		Value: Value,

		Now: Duration,
	) -> Submit_Outcome {
		if self.Closed {
			self.Counters.Rejected_Closed =
				self.Counters.Rejected_Closed.saturating_add(1);

			self.Sync_Gauges();

			return Submit_Outcome::Closed;
		}

		let Deadline = Now.checked_add(self.Options.Delay).unwrap_or(Now);

		if let Some(Existing) = self.Entries.get_mut(&Key) {
			Existing.Value = Value;

			Existing.Deadline = Deadline;

			Existing.Superseded = Existing.Superseded.saturating_add(1);

			self.Counters.Coalesced = self.Counters.Coalesced.saturating_add(1);

			self.Sync_Gauges();

			return Submit_Outcome::Coalesced;
		}

		if self.Entries.len() >= self.Options.Capacity {
			self.Counters.Rejected_Full =
				self.Counters.Rejected_Full.saturating_add(1);

			self.Sync_Gauges();

			return Submit_Outcome::Full;
		}

		self.Entries.insert(Key, Entry { Value, Deadline, Superseded: 0 });

		self.Counters.Accepted = self.Counters.Accepted.saturating_add(1);

		self.Sync_Gauges();

		Submit_Outcome::Accepted
	}

	/// The earliest remaining delay and generation to arm, if any.
	pub fn Arm_After(&self) -> Option<Arm> {
		if self.Closed {
			return None;
		}

		let Now = self.Clock.Uptime();

		let Earliest =
			self.Entries.values().map(|Entry| Entry.Deadline).min()?;

		Some(Arm {
			Delay: Earliest.saturating_sub(Now),
			Generation: self.Generation,
		})
	}

	/// Handles one timer tick carrying `Generation` at the clock's uptime.
	pub fn Tick(&mut self, Generation: u64) -> Tick_Outcome<Key, Value> {
		if self.Closed {
			return Tick_Outcome::Closed;
		}

		if Generation != self.Generation {
			self.Counters.Stale_Ticks =
				self.Counters.Stale_Ticks.saturating_add(1);

			self.Sync_Gauges();

			return Tick_Outcome::Stale;
		}

		let Now = self.Clock.Uptime();

		self.Counters.Ticks = self.Counters.Ticks.saturating_add(1);

		self.Generation = self.Generation.saturating_add(1);

		let Aged: Vec<Key> = self
			.Entries
			.iter()
			.filter(|(_, Entry)| Entry.Deadline <= Now)
			.map(|(Key, _)| Key.clone())
			.collect();

		if Aged.is_empty() {
			self.Counters.Idle_Ticks =
				self.Counters.Idle_Ticks.saturating_add(1);

			self.Sync_Gauges();

			return Tick_Outcome::Pending;
		}

		let mut Ready = Vec::with_capacity(Aged.len());

		for Key in Aged {
			if let Some(Entry) = self.Entries.remove(&Key) {
				Ready.push((Key, Entry.Value));
			}
		}

		let Count = Ready.len() as u64;

		self.Counters.Flushes = self.Counters.Flushes.saturating_add(1);

		self.Counters.Flushed_Entries =
			self.Counters.Flushed_Entries.saturating_add(Count);

		self.Sync_Gauges();

		Tick_Outcome::Ready { Entries: Ready }
	}

	/// Drains every pending entry in ascending key order and invalidates
	/// timers.
	pub fn Flush(&mut self) -> Vec<(Key, Value)> {
		if self.Closed {
			return Vec::new();
		}

		self.Generation = self.Generation.saturating_add(1);

		if self.Entries.is_empty() {
			self.Sync_Gauges();

			return Vec::new();
		}

		let Ready: Vec<(Key, Value)> = std::mem::take(&mut self.Entries)
			.into_iter()
			.map(|(Key, Entry)| (Key, Entry.Value))
			.collect();

		let Count = Ready.len() as u64;

		self.Counters.Manual_Flushes =
			self.Counters.Manual_Flushes.saturating_add(1);

		self.Counters.Flushed_Entries =
			self.Counters.Flushed_Entries.saturating_add(Count);

		self.Sync_Gauges();

		Ready
	}

	/// Permanently closes the coalescer and discards pending entries.
	pub fn Dispose(&mut self) -> Dispose_Outcome {
		if self.Closed {
			return Dispose_Outcome::Already_Closed;
		}

		self.Closed = true;

		self.Generation = self.Generation.saturating_add(1);

		let Discarded = self.Entries.len();

		self.Entries.clear();

		self.Counters.Discarded_Entries =
			self.Counters.Discarded_Entries.saturating_add(Discarded as u64);

		self.Sync_Gauges();

		Dispose_Outcome::Disposed { Discarded }
	}

	/// Typed snapshot of counters and gauges.
	pub fn Stats(&self) -> Statistics { self.Counters }

	/// Current number of pending keys.
	pub fn Pending(&self) -> usize { self.Entries.len() }

	/// Current generation.
	pub fn Generation(&self) -> u64 { self.Generation }

	/// Whether `Dispose` has closed this coalescer.
	pub fn Is_Closed(&self) -> bool { self.Closed }

	/// Current monotonic uptime reading of the injected clock.
	pub fn Uptime(&self) -> Duration { self.Clock.Uptime() }

	/// The injected clock shared with this coalescer's owners.
	pub fn Clock(&self) -> Arc<dyn Clock> { Arc::clone(&self.Clock) }

	/// Mirrors the owned state into the snapshot gauges.
	fn Sync_Gauges(&mut self) {
		self.Counters.Pending = self.Entries.len();

		self.Counters.Generation = self.Generation;

		self.Counters.Closed = self.Closed;
	}
}

impl<Key, Value> Coalescer<Key, Value>
where
	Key: Ord + Clone,
{
	/// The configured delay (used by tests and owners that report their
	/// bounds).
	pub fn Delay(&self) -> Duration { self.Options.Delay }

	/// Read-only view of the pending value for `Key`, if any.
	pub fn Get(&self, Key: &Key) -> Option<&Value> {
		self.Entries.get(Key).map(|Entry| &Entry.Value)
	}
}
