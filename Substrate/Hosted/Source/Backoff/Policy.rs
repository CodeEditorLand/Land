//! # Hosted::Backoff::Policy: named operation budgets, retry ledger and nested-call guard
//!
//! ## Contract
//!
//! - `OperationClass::{Interactive, Activation, Background, Stream}` each map
//!   to one `Policy` with a bounded total budget, attempt timeout, attempt
//!   ceiling and backoff bounds.
//! - `Policy::Backoff(FailedAttempt)` delegates to
//!   `Backoff::Exponential::Fn(FailedAttempt - 1, BackoffBase,
//!   BackoffMaximum)`.
//! - `Policy::Narrow(TotalBudget, AttemptTimeout, MaxAttempts)` may only shrink
//!   the class ceilings; every override is clamped, never widened.
//! - `Governor::New(Policy, NowMillis, ParentDeadlineMillis)` starts one call
//!   ledger. `ParentDeadlineMillis = Some(...)` marks a nested call: it shares
//!   the parent deadline, is clamped to one attempt and gets zero backoff.
//! - `Governor::Next(LastOutcome, NowMillis) -> Decision`: `Run { Attempt,
//!   Timeout }`, `Wait { Delay }` or `Done { Settlement, Counters }`. The total
//!   budget covers every attempt and backoff: attempt timeout is clamped to the
//!   remaining budget and backoff that would consume the remaining budget
//!   settles `BudgetExhausted`.
//! - `Governor::Cancel()` records caller cancellation; the next `Next` settles
//!   `Cancelled` (including while waiting or after a completed/failed outcome).
//! - Counters: `Submitted`, `Attempts`, `Retries`, `Succeeded`, `Failed`,
//!   `TimedOut`, `BudgetExhausted`, `Cancelled`, `Nested`, `BackoffWaitMillis`.
//!
//! ## Limits
//!
//! - Pure ledger and arithmetic only: no clock, sleep or future polling.
//!   Callers pass monotonic milliseconds, race the operation with
//!   `Decision::Run.Timeout`, sleep `Decision::Wait.Delay`, and wire their
//!   existing `Process::Cancellation`/future select before calling `Cancel()`.

use std::time::Duration;

use super::Exponential;

/// Named operation classes with distinct bounded budgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationClass {
	/// User-blocking call; tight total budget and at most one retry.
	Interactive,

	/// User-triggered activation; medium budget and bounded retries.
	Activation,

	/// Background maintenance; longer budget with capped exponential backoff.
	Background,

	/// Stream establishment; one attempt under a long bounded budget.
	Stream,
}

/// Resolved policy for one operation class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Named class that owns these ceilings.
	pub Class:OperationClass,

	/// Total budget across attempts, backoff and nested calls.
	pub TotalBudget:Duration,

	/// Per-attempt timeout, clamped to the remaining total budget.
	pub AttemptTimeout:Duration,

	/// Attempt ceiling, including the first attempt.
	pub MaxAttempts:u32,

	/// First retry delay; doubles per failed attempt.
	pub BackoffBase:Duration,

	/// Upper bound for the exponential retry delay.
	pub BackoffMaximum:Duration,
}

impl Policy {
	/// Resolve the single bounded policy for `Class`.
	pub fn Resolve(Class:OperationClass) -> Self {
		match Class {
			OperationClass::Interactive => {
				Self {
					Class,
					TotalBudget:Duration::from_millis(15_000),
					AttemptTimeout:Duration::from_millis(5_000),
					MaxAttempts:2,
					BackoffBase:Duration::from_millis(25),
					BackoffMaximum:Duration::from_millis(100),
				}
			},

			OperationClass::Activation => {
				Self {
					Class,
					TotalBudget:Duration::from_millis(20_000),
					AttemptTimeout:Duration::from_millis(10_000),
					MaxAttempts:3,
					BackoffBase:Duration::from_millis(100),
					BackoffMaximum:Duration::from_millis(1_000),
				}
			},

			OperationClass::Background => {
				Self {
					Class,
					TotalBudget:Duration::from_millis(120_000),
					AttemptTimeout:Duration::from_millis(15_000),
					MaxAttempts:4,
					BackoffBase:Duration::from_millis(100),
					BackoffMaximum:Duration::from_millis(2_000),
				}
			},

			OperationClass::Stream => {
				Self {
					Class,
					TotalBudget:Duration::from_millis(300_000),
					AttemptTimeout:Duration::from_millis(300_000),
					MaxAttempts:1,
					BackoffBase:Duration::ZERO,
					BackoffMaximum:Duration::ZERO,
				}
			},
		}
	}

	/// Shrink one class policy; overrides are clamped to the class ceilings.
	pub fn Narrow(
		self,
		TotalBudget:Option<Duration>,
		AttemptTimeout:Option<Duration>,
		MaxAttempts:Option<u32>,
	) -> Self {
		let Total = TotalBudget
			.map(|Value| Clamp_Duration(Value, self.TotalBudget))
			.unwrap_or(self.TotalBudget);

		let Attempt = AttemptTimeout
			.map(|Value| Clamp_Duration(Value, self.AttemptTimeout.min(Total)))
			.unwrap_or(self.AttemptTimeout.min(Total));

		let Attempts = MaxAttempts
			.map(|Value| Value.clamp(1, self.MaxAttempts))
			.unwrap_or(self.MaxAttempts);

		Self {
			TotalBudget:Total,

			AttemptTimeout:Attempt,

			MaxAttempts:Attempts,

			..self
		}
	}

	/// Exponential delay after `FailedAttempt` (1-based), reusing the shared
	/// arithmetic.
	pub fn Backoff(&self, FailedAttempt:u32) -> Duration {
		if self.BackoffBase.is_zero() || self.BackoffMaximum.is_zero() {
			return Duration::ZERO;
		}

		Exponential::Fn(
			FailedAttempt.saturating_sub(1),
			self.BackoffBase,
			self.BackoffMaximum,
		)
	}
}

/// One call's bounded counters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
	/// Calls admitted, including nested calls.
	pub Submitted:u64,

	/// Operation invocations started.
	pub Attempts:u64,

	/// Attempts after the first within one call.
	pub Retries:u64,

	/// Calls settled `Succeeded`.
	pub Succeeded:u64,

	/// Calls settled `Failed` or terminally `TimedOut`.
	pub Failed:u64,

	/// Attempts settled by the per-attempt timeout.
	pub TimedOut:u64,

	/// Calls settled by the total budget.
	pub BudgetExhausted:u64,

	/// Calls settled by caller cancellation.
	pub Cancelled:u64,

	/// Calls detected as nested and clamped to one attempt.
	pub Nested:u64,

	/// Total backoff delay waited, in milliseconds.
	pub BackoffWaitMillis:u64,
}

/// Outcome reported by the caller after one attempt settles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptOutcome {
	/// Attempt completed successfully.
	Completed,

	/// Attempt failed with an error.
	Failed,

	/// Attempt hit its timeout.
	TimedOut,

	/// Attempt was cut short by the total budget.
	BudgetExhausted,

	/// Attempt observed caller cancellation.
	Cancelled,
}

/// Terminal settlement of one governed call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settlement {
	/// Call completed successfully.
	Succeeded,

	/// Call exhausted its attempts or reported a non-retryable failure.
	Failed,

	/// Call exhausted its attempts with the last attempt timing out.
	TimedOut,

	/// Call exhausted its total budget.
	BudgetExhausted,

	/// Call was cancelled by the caller.
	Cancelled,
}

/// Next step for the caller's retry loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
	/// Run the numbered attempt under the bounded timeout.
	Run {
		/// 1-based attempt number.
		Attempt:u32,

		/// Timeout for this attempt, already clamped to remaining budget.
		Timeout:Duration,
	},

	/// Wait the bounded delay, then call `Next(None, Now)` again.
	Wait {
		/// Backoff delay, strictly smaller than the remaining budget.
		Delay:Duration,
	},

	/// Stop the loop with the terminal settlement and counters.
	Done {
		/// Terminal settlement.
		Settlement:Settlement,

		/// Final counters snapshot.
		Counters:Counters,
	},
}

/// Pure retry, budget and nesting ledger for one governed call.
#[derive(Clone, Debug)]
pub struct Governor {
	Policy:Policy,

	DeadlineMillis:u64,

	Attempts:u32,

	Waiting:bool,

	PendingWaitMillis:u64,

	Cancelled:bool,

	Counters:Counters,
}

impl Governor {
	/// Start one ledger at `NowMillis`; `ParentDeadlineMillis` marks a nested
	/// call.
	pub fn New(
		Policy:Policy,

		NowMillis:u64,

		ParentDeadlineMillis:Option<u64>,
	) -> Self {
		let mut Effective = Policy;

		let mut DeadlineMillis =
			NowMillis.saturating_add(Millis(Policy.TotalBudget));

		let mut Counters = Counters { Submitted:1, ..Counters::default() };

		if let Some(Parent) = ParentDeadlineMillis {
			DeadlineMillis = DeadlineMillis.min(Parent);

			Effective.MaxAttempts = 1;

			Effective.BackoffBase = Duration::ZERO;

			Effective.BackoffMaximum = Duration::ZERO;

			Counters.Nested = 1;
		}

		Self {
			Policy:Effective,

			DeadlineMillis,

			Attempts:0,

			Waiting:false,

			PendingWaitMillis:0,

			Cancelled:false,

			Counters,
		}
	}

	/// Absolute deadline shared with nested calls, in the caller's millisecond
	/// clock.
	pub fn Deadline_Millis(&self) -> u64 { self.DeadlineMillis }

	/// Record caller cancellation; the next `Next` settles `Cancelled`.
	pub fn Cancel(&mut self) { self.Cancelled = true; }

	/// Advance the ledger: start an attempt, wait bounded backoff, or settle.
	pub fn Next(
		&mut self,

		LastOutcome:Option<AttemptOutcome>,

		NowMillis:u64,
	) -> Decision {
		if self.Cancelled {
			return self.Finish(Settlement::Cancelled);
		}

		if let Some(Outcome) = LastOutcome {
			match Outcome {
				AttemptOutcome::Completed => {
					return self.Finish(Settlement::Succeeded);
				},

				AttemptOutcome::Cancelled => {
					return self.Finish(Settlement::Cancelled);
				},

				AttemptOutcome::BudgetExhausted => {
					return self.Finish(Settlement::BudgetExhausted);
				},

				AttemptOutcome::TimedOut => {
					if NowMillis >= self.DeadlineMillis {
						return self.Finish(Settlement::BudgetExhausted);
					}

					self.Counters.TimedOut =
						self.Counters.TimedOut.saturating_add(1);
				},

				AttemptOutcome::Failed => {},
			}

			if self.Attempts >= self.Policy.MaxAttempts {
				let Settlement = if Outcome == AttemptOutcome::TimedOut {
					Settlement::TimedOut
				} else {
					Settlement::Failed
				};

				return self.Finish(Settlement);
			}

			if NowMillis >= self.DeadlineMillis {
				return self.Finish(Settlement::BudgetExhausted);
			}

			let Delay = self.Policy.Backoff(self.Attempts);

			let DelayMillis = Millis(Delay);

			let Remaining = self.DeadlineMillis.saturating_sub(NowMillis);

			if DelayMillis >= Remaining {
				return self.Finish(Settlement::BudgetExhausted);
			}

			self.Waiting = true;

			self.PendingWaitMillis = DelayMillis;

			return Decision::Wait { Delay };
		}

		if self.Waiting {
			self.Waiting = false;

			self.Counters.BackoffWaitMillis = self
				.Counters
				.BackoffWaitMillis
				.saturating_add(self.PendingWaitMillis);

			self.PendingWaitMillis = 0;
		}

		if NowMillis >= self.DeadlineMillis {
			return self.Finish(Settlement::BudgetExhausted);
		}

		self.Attempts = self.Attempts.saturating_add(1);

		self.Counters.Attempts = self.Counters.Attempts.saturating_add(1);

		if self.Attempts > 1 {
			self.Counters.Retries = self.Counters.Retries.saturating_add(1);
		}

		let Remaining = self.DeadlineMillis.saturating_sub(NowMillis);

		let Timeout = Millis(self.Policy.AttemptTimeout).min(Remaining).max(1);

		Decision::Run {
			Attempt:self.Attempts,

			Timeout:Duration::from_millis(Timeout),
		}
	}

	/// Record the terminal settlement and snapshot the counters.
	fn Finish(&mut self, Settlement:Settlement) -> Decision {
		match Settlement {
			Settlement::Succeeded => {
				self.Counters.Succeeded =
					self.Counters.Succeeded.saturating_add(1);
			},

			Settlement::BudgetExhausted => {
				self.Counters.BudgetExhausted =
					self.Counters.BudgetExhausted.saturating_add(1);
			},

			Settlement::Cancelled => {
				self.Counters.Cancelled =
					self.Counters.Cancelled.saturating_add(1);
			},

			Settlement::Failed | Settlement::TimedOut => {
				self.Counters.Failed = self.Counters.Failed.saturating_add(1);
			},
		}

		Decision::Done { Settlement, Counters:self.Counters }
	}
}

/// Whole milliseconds, saturating at `u64::MAX`.
fn Millis(Value:Duration) -> u64 {
	Value.as_millis().min(u64::MAX as u128) as u64
}

/// Clamp a narrowing duration override to `1ms..=Maximum`.
fn Clamp_Duration(Value:Duration, Maximum:Duration) -> Duration {
	Value.max(Duration::from_millis(1)).min(Maximum)
}
