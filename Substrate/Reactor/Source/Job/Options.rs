//! # Reactor::Job::Options: bounds and deadline of one job broker
//!
//! ## Contract
//!
//! - `default()` MUST use the session defaults: capacity 64, completion
//!   capacity 64, max in flight 2, timeout 3600 seconds, ledger 32 and
//!   `ledger_rejected` true.
//! - `normalized()` MUST clamp capacity and completion capacity into
//!   `1..=4096`, max in flight into `1..=64` and ledger into `0..=1024`,
//!   leaving the timeout unchanged.
//!
//! ## Limits
//!
//! - `Options` is a value description; clamping happens in `normalized`, which
//!   `start` applies before constructing the session.

use std::time::Duration;

/// Bounds and deadline of one job broker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
	/// Bounded command mailbox of the session actor (clamped `1..=4096`).
	pub capacity: usize,

	/// Bounded completion mailbox of the forwarding proactor (clamped
	/// `1..=4096`).
	pub completion_capacity: usize,

	/// Maximum admitted jobs holding a permit (clamped `1..=64`).
	pub max_in_flight: usize,

	/// Total deadline of one admitted job, including every wait it performs.
	pub timeout: Duration,

	/// Bounded ledger capacity (`0..=1024`; zero retains nothing and counts
	/// every record as dropped).
	pub ledger: usize,

	/// Whether a refused submission appends a `Rejected` ledger row. Counters
	/// and `Event::Rejected` are updated either way.
	pub ledger_rejected: bool,
}

impl Default for Options {
	fn default() -> Self {
		Self {
			capacity: 64,

			completion_capacity: 64,

			max_in_flight: 2,

			timeout: Duration::from_secs(3600),

			ledger: 32,

			ledger_rejected: true,
		}
	}
}

impl Options {
	/// Clamp every bound into its documented range.
	pub fn normalized(mut self) -> Self {
		self.capacity = self.capacity.clamp(1, 4096);

		self.completion_capacity = self.completion_capacity.clamp(1, 4096);

		self.max_in_flight = self.max_in_flight.clamp(1, 64);

		self.ledger = self.ledger.min(1024);

		self
	}
}
