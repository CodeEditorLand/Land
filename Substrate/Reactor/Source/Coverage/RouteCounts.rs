//! # Reactor::Coverage::RouteCounts: per-route totals for a coverage report
//!
//! ## Contract
//!
//! - `increment(decision)` MUST add one to the matching route counter.
//! - `count(decision)` MUST return the counter for any decision, including
//!   `Alias(_)`.
//! - `total()` MUST equal the sum of all six counters; `covered()` MUST equal
//!   `total() - unavailable`; `missing()` MUST equal `unavailable`.
//!
//! ## Limits
//!
//! - Counts are per sample; they do not measure calls or time.

/// Per-route totals for a coverage report (every count is a ContainerCount; 1
/// sample = 1 C).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RouteCounts {
	/// Samples routed to `Decision::Native`.
	pub native: Carrier::ContainerCount,

	/// Samples routed to `Decision::Alias`.
	pub alias: Carrier::ContainerCount,

	/// Samples routed to `Decision::Generic`.
	pub generic: Carrier::ContainerCount,

	/// Samples routed to `Decision::Delegate`.
	pub delegate: Carrier::ContainerCount,

	/// Samples routed to `Decision::DiscardAck`.
	pub discard_ack: Carrier::ContainerCount,

	/// Samples routed to `Decision::Unavailable`.
	pub unavailable: Carrier::ContainerCount,
}

impl RouteCounts {
	/// Add one sample to the counter for `decision`.
	pub fn increment(&mut self, decision: Decision) {
		match decision {
			Decision::Native => self.native += Carrier::ContainerCount::One(),

			Decision::Alias(_) => self.alias += Carrier::ContainerCount::One(),

			Decision::Generic => self.generic += Carrier::ContainerCount::One(),

			Decision::Delegate => {
				self.delegate += Carrier::ContainerCount::One()
			},

			Decision::DiscardAck => {
				self.discard_ack += Carrier::ContainerCount::One()
			},

			Decision::Unavailable => {
				self.unavailable += Carrier::ContainerCount::One()
			},
		}
	}

	/// The counter for `decision`.
	pub fn count(&self, decision: Decision) -> Carrier::ContainerCount {
		match decision {
			Decision::Native => self.native,

			Decision::Alias(_) => self.alias,

			Decision::Generic => self.generic,

			Decision::Delegate => self.delegate,

			Decision::DiscardAck => self.discard_ack,

			Decision::Unavailable => self.unavailable,
		}
	}

	/// The total number of samples.
	pub fn total(&self) -> Carrier::ContainerCount {
		self.native
			+ self.alias
			+ self.generic
			+ self.delegate
			+ self.discard_ack
			+ self.unavailable
	}

	/// Samples covered by a non-`Unavailable` route.
	pub fn covered(&self) -> Carrier::ContainerCount {
		self.total().Saturating_Sub(self.unavailable)
	}

	/// Samples whose route is `Unavailable`.
	pub fn missing(&self) -> Carrier::ContainerCount { self.unavailable }
}

use super::Decision;
