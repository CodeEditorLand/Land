//! # Hosted::Execution::BestEffort::Metrics::Metrics: typed outcome and attempt counters
//!
//! ## Contract
//!
//! - `Metrics` MUST expose one `u64` counter per outcome category plus
//!   `attempts`: `delivered`, `queued`, `degraded`, `skipped`, `dropped`,
//!   `failed`.
//! - `record(outcome)` MUST increment exactly the counter of the outcome's kind
//!   by one, saturating at `u64::MAX`.
//! - `record_attempts(n)` MUST add `n` to `attempts`, saturating at `u64::MAX`;
//!   `record_attempted` MUST record both the attempts and the outcome of one
//!   `Attempted` result.
//! - `total` MUST be the saturating sum of every outcome counter; `is_empty`
//!   MUST be true when every counter is zero.
//!
//! ## Limits
//!
//! - Plain value counters; no atomics, no time window and no reset-on-read.
//!   Wrap them in a lock or atomics at the call site if shared.

/// Typed counters for best-effort attempts and outcomes (every count is a
/// ContainerCount; 1 event = 1 C).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metrics {
	/// Total attempts spent by retried operations.
	pub attempts: ContainerCount,

	/// Outcomes that completed with their value.
	pub delivered: ContainerCount,

	/// Outcomes accepted and parked for asynchronous delivery.
	pub queued: ContainerCount,

	/// Outcomes accepted through a fallback route.
	pub degraded: ContainerCount,

	/// Outcomes intentionally not attempted.
	pub skipped: ContainerCount,

	/// Outcomes evicted or refused by a bounded capacity.
	pub dropped: ContainerCount,

	/// Outcomes that failed after their attempt budget.
	pub failed: ContainerCount,
}

impl Metrics {
	/// Build zeroed counters.
	pub const fn new() -> Self {
		Self {
			attempts: ContainerCount::Zero(),

			delivered: ContainerCount::Zero(),

			queued: ContainerCount::Zero(),

			degraded: ContainerCount::Zero(),

			skipped: ContainerCount::Zero(),

			dropped: ContainerCount::Zero(),

			failed: ContainerCount::Zero(),
		}
	}

	/// Count one outcome in its category.
	pub fn record<T>(&mut self, outcome: &super::Outcome::Outcome<T>) {
		match outcome {
			super::Outcome::Outcome::Delivered { .. } => {
				self.delivered =
					self.delivered.Saturating_Add(ContainerCount::One());
			},

			super::Outcome::Outcome::Queued { .. } => {
				self.queued = self.queued.Saturating_Add(ContainerCount::One());
			},

			super::Outcome::Outcome::Degraded { .. } => {
				self.degraded =
					self.degraded.Saturating_Add(ContainerCount::One());
			},

			super::Outcome::Outcome::Skipped { .. } => {
				self.skipped =
					self.skipped.Saturating_Add(ContainerCount::One());
			},

			super::Outcome::Outcome::Dropped { .. } => {
				self.dropped =
					self.dropped.Saturating_Add(ContainerCount::One());
			},

			super::Outcome::Outcome::Failed { .. } => {
				self.failed = self.failed.Saturating_Add(ContainerCount::One());
			},
		}
	}

	/// Add `attempts` to the attempt counter.
	pub fn record_attempts(&mut self, attempts: u32) {
		self.attempts = self
			.attempts
			.Saturating_Add(ContainerCount::New(u64::from(attempts)));
	}

	/// Count both the attempts and the outcome of one `Attempted` result.
	pub fn record_attempted<T, E>(
		&mut self,

		attempted: &super::Attempted::Attempted<T, E>,
	) {
		self.record_attempts(attempted.attempts);

		self.record(&attempted.outcome);
	}

	/// The saturating sum of every outcome counter.
	pub fn total(&self) -> ContainerCount {
		self.delivered
			.Saturating_Add(self.queued)
			.Saturating_Add(self.degraded)
			.Saturating_Add(self.skipped)
			.Saturating_Add(self.dropped)
			.Saturating_Add(self.failed)
	}

	/// Whether every counter is zero.
	pub fn is_empty(&self) -> bool {
		self.attempts == ContainerCount::Zero()
			&& self.delivered == ContainerCount::Zero()
			&& self.queued == ContainerCount::Zero()
			&& self.degraded == ContainerCount::Zero()
			&& self.skipped == ContainerCount::Zero()
			&& self.dropped == ContainerCount::Zero()
			&& self.failed == ContainerCount::Zero()
	}
}

use Carrier::ContainerCount;
