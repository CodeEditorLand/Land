//! # Hosted::Execution::BestEffort::Metrics: typed outcome and attempt counters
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

/// Typed counters for best-effort attempts and outcomes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metrics {

	/// Total attempts spent by retried operations.
	pub attempts:u64,

	/// Outcomes that completed with their value.
	pub delivered:u64,

	/// Outcomes accepted and parked for asynchronous delivery.
	pub queued:u64,

	/// Outcomes accepted through a fallback route.
	pub degraded:u64,

	/// Outcomes intentionally not attempted.
	pub skipped:u64,

	/// Outcomes evicted or refused by a bounded capacity.
	pub dropped:u64,

	/// Outcomes that failed after their attempt budget.
	pub failed:u64,
}

impl Metrics {

	/// Build zeroed counters.
	pub const fn new() -> Self {
		Self {
			attempts:0,

			delivered:0,

			queued:0,

			degraded:0,

			skipped:0,

			dropped:0,

			failed:0,
		}
	}

	/// Count one outcome in its category.
	pub fn record<T>(&mut self, outcome:&super::Outcome<T>) {
		match outcome {
			super::Outcome::Delivered { .. } => {
				self.delivered = self.delivered.saturating_add(1);
			},

			super::Outcome::Queued { .. } => {
				self.queued = self.queued.saturating_add(1);
			},

			super::Outcome::Degraded { .. } => {
				self.degraded = self.degraded.saturating_add(1);
			},

			super::Outcome::Skipped { .. } => {
				self.skipped = self.skipped.saturating_add(1);
			},

			super::Outcome::Dropped { .. } => {
				self.dropped = self.dropped.saturating_add(1);
			},

			super::Outcome::Failed { .. } => {
				self.failed = self.failed.saturating_add(1);
			},
		}
	}

	/// Add `attempts` to the attempt counter.
	pub fn record_attempts(&mut self, attempts:u32) {
		self.attempts = self.attempts.saturating_add(u64::from(attempts));
	}

	/// Count both the attempts and the outcome of one `Attempted` result.
	pub fn record_attempted<T, E>(
		&mut self,

		attempted:&super::Attempted<T, E>,
	) {
		self.record_attempts(attempted.attempts);

		self.record(&attempted.outcome);
	}

	/// The saturating sum of every outcome counter.
	pub fn total(&self) -> u64 {
		self.delivered
			.saturating_add(self.queued)
			.saturating_add(self.degraded)
			.saturating_add(self.skipped)
			.saturating_add(self.dropped)
			.saturating_add(self.failed)
	}

	/// Whether every counter is zero.
	pub fn is_empty(&self) -> bool {
		self.attempts == 0
			&& self.delivered == 0
			&& self.queued == 0
			&& self.degraded == 0
			&& self.skipped == 0
			&& self.dropped == 0
			&& self.failed == 0
	}
}
