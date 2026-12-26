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

/// Per-route totals for a coverage report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RouteCounts {

	/// Samples routed to `Decision::Native`.
	pub native:usize,

	/// Samples routed to `Decision::Alias`.
	pub alias:usize,

	/// Samples routed to `Decision::Generic`.
	pub generic:usize,

	/// Samples routed to `Decision::Delegate`.
	pub delegate:usize,

	/// Samples routed to `Decision::DiscardAck`.
	pub discard_ack:usize,

	/// Samples routed to `Decision::Unavailable`.
	pub unavailable:usize,
}

impl RouteCounts {

	/// Add one sample to the counter for `decision`.
	pub fn increment(&mut self, decision:Decision) {
		match decision {
			Decision::Native => self.native += 1,

			Decision::Alias(_) => self.alias += 1,

			Decision::Generic => self.generic += 1,

			Decision::Delegate => self.delegate += 1,

			Decision::DiscardAck => self.discard_ack += 1,

			Decision::Unavailable => self.unavailable += 1,
		}
	}

	/// The counter for `decision`.
	pub fn count(&self, decision:Decision) -> usize {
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
	pub fn total(&self) -> usize {
		self.native
			+ self.alias
			+ self.generic
			+ self.delegate
			+ self.discard_ack
			+ self.unavailable
	}

	/// Samples covered by a non-`Unavailable` route.
	pub fn covered(&self) -> usize { self.total() - self.unavailable }

	/// Samples whose route is `Unavailable`.
	pub fn missing(&self) -> usize { self.unavailable }
}

use super::Decision;
