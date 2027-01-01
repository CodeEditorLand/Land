//! # Hosted::Backoff::Policy: named operation budgets, retry ledger and nested-call guard
//!
//! ## Contract
//!
//! - `OperationClass::{Interactive, Activation, Background, Stream}` each map
//!   to one `Policy` with a bounded total budget, attempt timeout, attempt
//!   ceiling and backoff bounds.
//! - `Operation_Classes` is the single authored timeout/retry table. It is also
//!   the only decision family projected by `Maintain.DecisionPolicy`;
//!   `Class_Ceilings` reads its rows for every shared value so class budgets
//!   and operation exceptions cannot drift apart. `Policy::Resolve(Class)`
//!   reads `Class_Ceilings`, never a second hand-written numeric table.
//! - `Operation_Timeout_Milliseconds(Class)` and
//!   `Operation_Retry_Milliseconds(Class)` are the const lookup API over
//!   `Operation_Classes`, usable in `const` initializers so consumers never
//!   restate a timeout or retry literal. An unknown class panics at compile
//!   time (const context) or runtime; every consumer names an authored row.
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

/// One authored operation-class timeout/retry policy exception.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation_Class {
	/// Operation class key, e.g. `Rpc.Request`.
	pub Class: &'static str,

	/// Timeout in milliseconds (0 = no timeout).
	pub Timeout_Milliseconds: u64,

	/// Retry/backoff interval in milliseconds (0 = no retry interval).
	pub Retry_Milliseconds: u64,

	/// Why the class holds and which literals it replaces.
	pub Reason: &'static str,
}

/// The single authored timeout/retry table. `Maintain.DecisionPolicy`
/// re-exports these rows as its only decision family, and `Class_Ceilings`
/// reads the same rows for shared values. Every timeout or retry literal a
/// consumer needs must resolve to one of these rows by class; never keep a
/// local literal or a second numeric table.
pub const Operation_Classes: &[Operation_Class] = &[
	Operation_Class {
		Class: "Rpc.Request",

		Timeout_Milliseconds: 15_000,

		Retry_Milliseconds: 0,

		Reason: "UI request relay timeout; replaces InstallUIRequests.ts and InstallTests.ts literals",
	},
	Operation_Class {
		Class: "Rpc.Notification",

		Timeout_Milliseconds: 5_000,

		Retry_Milliseconds: 0,

		Reason: "Notification relay timeout; replaces RelayNotificationToMountain.ts literal",
	},
	Operation_Class {
		Class: "Rpc.EditorFlow.ResolveEditorIDForURI",

		Timeout_Milliseconds: 4_000,

		Retry_Milliseconds: 0,

		Reason: "Editor identifier resolution timeout; replaces ResolveEditorIDForURI.ts default",
	},
	Operation_Class {
		Class: "Rpc.ReactorBestEffort.Backoff",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 25,

		Reason: "Best-effort reactor backoff; replaces ReactorBestEffort/Config.rs constant",
	},
	Operation_Class {
		Class: "Boot.ServiceReadiness",

		Timeout_Milliseconds: 5_000,

		Retry_Milliseconds: 0,

		Reason: "Service readiness wait budget; replaces Sky WaitForServices/WaitForHostInvoke/WaitForTauriInvoke defaults",
	},
	Operation_Class {
		Class: "Bridge.ServiceReadiness.Retry",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 500,

		Reason: "Service readiness poll interval; replaces InstallTaskService.ts retry literal",
	},
	Operation_Class {
		Class: "Bridge.WiringRetry",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 250,

		Reason: "Sky bridge wiring retry delay; replaces InstallSkyBridge.ts literal",
	},
	Operation_Class {
		Class: "ProblemMatcher.Ready",

		Timeout_Milliseconds: 1_500,

		Retry_Milliseconds: 0,

		Reason: "Problem matcher readiness timeout; replaces InstallTaskService.ts literal",
	},
	Operation_Class {
		Class: "Storage.Flush",

		Timeout_Milliseconds: 1_500,

		Retry_Milliseconds: 0,

		Reason: "Storage flush timeout; replaces Cocoon Main.ts literal",
	},
	Operation_Class {
		Class: "Search.CancelPoll",

		Timeout_Milliseconds: 25,

		Retry_Milliseconds: 0,

		Reason: "Search cancellation poll interval; replaces SearchLane.rs constant",
	},
	Operation_Class {
		Class: "Telemetry.RetryBase",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 100,

		Reason: "OTLP retry base delay; replaces CaptureSpan.ts literal",
	},
	Operation_Class {
		Class: "Telemetry.RetryCap",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 2_000,

		Reason: "OTLP retry cap delay; replaces CaptureSpan.ts literal",
	},
	Operation_Class {
		Class: "DebugREPL.Eval",

		Timeout_Milliseconds: 5_000,

		Retry_Milliseconds: 0,

		Reason: "DebugREPL eval form timeout; replaces Forms/Eval.rs literal",
	},
	Operation_Class {
		Class: "DebugREPL.Call",

		Timeout_Milliseconds: 30_000,

		Retry_Milliseconds: 0,

		Reason: "DebugREPL call form timeout; replaces Forms/Call.rs literal",
	},
	Operation_Class {
		Class: "DebugREPL.UI",

		Timeout_Milliseconds: 15_000,

		Retry_Milliseconds: 0,

		Reason: "DebugREPL UI form timeout; replaces Forms/UI.rs literal",
	},
	Operation_Class {
		Class: "DebugREPL.Snapshot",

		Timeout_Milliseconds: 5_000,

		Retry_Milliseconds: 0,

		Reason: "DebugREPL snapshot form timeout; replaces Snapshot/Commands.rs and Snapshot/Icons.rs literals",
	},
	Operation_Class {
		Class: "DebugREPL.Snapshot.Documents",

		Timeout_Milliseconds: 2_000,

		Retry_Milliseconds: 0,

		Reason: "DebugREPL document snapshot timeout; replaces Snapshot/Documents.rs literal",
	},
	Operation_Class {
		Class: "Document.MissingRetry",

		Timeout_Milliseconds: 400,

		Retry_Milliseconds: 80,

		Reason: "Transient missing-document provider retry budget and initial backoff; replaces RetryMissingDocument.ts defaults",
	},
	Operation_Class {
		Class: "Relay.Request",

		Timeout_Milliseconds: 5_000,

		Retry_Milliseconds: 0,

		Reason: "Default Cocoon Relay RPC timeout; replaces CreateRelay.ts default literal",
	},
	Operation_Class {
		Class: "Relay.ShowMessage",

		Timeout_Milliseconds: 300_000,

		Retry_Milliseconds: 0,

		Reason: "Relay showMessage user-reply wait budget; replaces CreateRelay.ts showMessage default literal",
	},
	Operation_Class {
		Class: "Relay.Activation",

		Timeout_Milliseconds: 30_000,

		Retry_Milliseconds: 0,

		Reason: "Relay extension activation-critical call budget; replaces CreateRelay.ts activation default literal",
	},
	Operation_Class {
		Class: "Relay.RetryBase",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 20,

		Reason: "Relay flow-controller exponential retry base delay; replaces Flow/Limits.ts RetryBaseDelayMs literal",
	},
	Operation_Class {
		Class: "Relay.RetryCap",

		Timeout_Milliseconds: 0,

		Retry_Milliseconds: 200,

		Reason: "Relay flow-controller exponential retry delay ceiling; replaces Flow/Limits.ts RetryMaxDelayMs literal",
	},
];

/// One authored ceiling row for a generic `OperationClass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Class_Ceiling {
	/// Generic class that owns these ceilings.
	pub Class: OperationClass,

	/// Total budget across attempts, backoff and nested calls.
	pub Total_Budget_Milliseconds: u64,

	/// Per-attempt timeout, clamped to the remaining total budget.
	pub Attempt_Timeout_Milliseconds: u64,

	/// Attempt ceiling, including the first attempt.
	pub Max_Attempts: u32,

	/// First retry delay; doubles per failed attempt.
	pub Backoff_Base_Milliseconds: u64,

	/// Upper bound for the exponential retry delay.
	pub Backoff_Maximum_Milliseconds: u64,
}

/// Byte equality usable from the const ceiling table.
const fn Bytes_Equal(Left: &[u8], Right: &[u8]) -> bool {
	if Left.len() != Right.len() {
		return false;
	}

	let mut Index = 0;

	while Index < Left.len() {
		if Left[Index] != Right[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Authored timeout of `Class` in `Operation_Classes`.
const fn Timeout_Of(Class: &str) -> u64 {
	let Target = Class.as_bytes();

	let mut Index = 0;

	while Index < Operation_Classes.len() {
		let Row = &Operation_Classes[Index];

		if Bytes_Equal(Row.Class.as_bytes(), Target) {
			return Row.Timeout_Milliseconds;
		}

		Index += 1;
	}

	panic!("operation class has no authored timeout row");
}

/// Authored retry of `Class` in `Operation_Classes`.
const fn Retry_Of(Class: &str) -> u64 {
	let Target = Class.as_bytes();

	let mut Index = 0;

	while Index < Operation_Classes.len() {
		let Row = &Operation_Classes[Index];

		if Bytes_Equal(Row.Class.as_bytes(), Target) {
			return Row.Retry_Milliseconds;
		}

		Index += 1;
	}

	panic!("operation class has no authored retry row");
}

/// Authored timeout of `Class` in milliseconds from `Operation_Classes`.
pub const fn Operation_Timeout_Milliseconds(Class: &str) -> u64 {
	Timeout_Of(Class)
}

/// Authored retry interval of `Class` in milliseconds from `Operation_Classes`.
pub const fn Operation_Retry_Milliseconds(Class: &str) -> u64 {
	Retry_Of(Class)
}

/// The single authored class-ceiling table. Every value shared with an
/// `Operation_Classes` row is read from that row; only class-only values
/// (budgets, attempt ceilings and the activation/stream bounds) are authored
/// here.
pub const Class_Ceilings: &[Class_Ceiling] = &[
	Class_Ceiling {
		Class: OperationClass::Interactive,

		Total_Budget_Milliseconds: Timeout_Of("Rpc.Request"),

		Attempt_Timeout_Milliseconds: Timeout_Of("Rpc.Notification"),

		Max_Attempts: 2,

		Backoff_Base_Milliseconds: Retry_Of("Rpc.ReactorBestEffort.Backoff"),

		Backoff_Maximum_Milliseconds: Retry_Of("Telemetry.RetryBase"),
	},
	Class_Ceiling {
		Class: OperationClass::Activation,

		Total_Budget_Milliseconds: 20_000,

		Attempt_Timeout_Milliseconds: 10_000,

		Max_Attempts: 3,

		Backoff_Base_Milliseconds: Retry_Of("Telemetry.RetryBase"),

		Backoff_Maximum_Milliseconds: 1_000,
	},
	Class_Ceiling {
		Class: OperationClass::Background,

		Total_Budget_Milliseconds: 120_000,

		Attempt_Timeout_Milliseconds: Timeout_Of("Rpc.Request"),

		Max_Attempts: 4,

		Backoff_Base_Milliseconds: Retry_Of("Telemetry.RetryBase"),

		Backoff_Maximum_Milliseconds: Retry_Of("Telemetry.RetryCap"),
	},
	Class_Ceiling {
		Class: OperationClass::Stream,

		Total_Budget_Milliseconds: 300_000,

		Attempt_Timeout_Milliseconds: 300_000,

		Max_Attempts: 1,

		Backoff_Base_Milliseconds: 0,

		Backoff_Maximum_Milliseconds: 0,
	},
];

/// Resolved policy for one operation class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Named class that owns these ceilings.
	pub Class: OperationClass,

	/// Total budget across attempts, backoff and nested calls.
	pub TotalBudget: Duration,

	/// Per-attempt timeout, clamped to the remaining total budget.
	pub AttemptTimeout: Duration,

	/// Attempt ceiling, including the first attempt.
	pub MaxAttempts: u32,

	/// First retry delay; doubles per failed attempt.
	pub BackoffBase: Duration,

	/// Upper bound for the exponential retry delay.
	pub BackoffMaximum: Duration,
}

impl Policy {
	/// Resolve the single bounded policy for `Class`.
	pub fn Resolve(Class: OperationClass) -> Self {
		let Ceiling = Class_Ceilings
			.iter()
			.find(|Each| Each.Class == Class)
			.expect("every operation class has one authored ceiling");

		Self {
			Class,

			TotalBudget: Duration::from_millis(
				Ceiling.Total_Budget_Milliseconds,
			),

			AttemptTimeout: Duration::from_millis(
				Ceiling.Attempt_Timeout_Milliseconds,
			),

			MaxAttempts: Ceiling.Max_Attempts,

			BackoffBase: Duration::from_millis(
				Ceiling.Backoff_Base_Milliseconds,
			),

			BackoffMaximum: Duration::from_millis(
				Ceiling.Backoff_Maximum_Milliseconds,
			),
		}
	}

	/// Shrink one class policy; overrides are clamped to the class ceilings.
	pub fn Narrow(
		self,

		TotalBudget: Option<Duration>,

		AttemptTimeout: Option<Duration>,

		MaxAttempts: Option<u32>,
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
			TotalBudget: Total,

			AttemptTimeout: Attempt,

			MaxAttempts: Attempts,

			..self
		}
	}

	/// Exponential delay after `FailedAttempt` (1-based), reusing the shared
	/// arithmetic.
	pub fn Backoff(&self, FailedAttempt: u32) -> Duration {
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
	pub Submitted: u64,

	/// Operation invocations started.
	pub Attempts: u64,

	/// Attempts after the first within one call.
	pub Retries: u64,

	/// Calls settled `Succeeded`.
	pub Succeeded: u64,

	/// Calls settled `Failed` or terminally `TimedOut`.
	pub Failed: u64,

	/// Attempts settled by the per-attempt timeout.
	pub TimedOut: u64,

	/// Calls settled by the total budget.
	pub BudgetExhausted: u64,

	/// Calls settled by caller cancellation.
	pub Cancelled: u64,

	/// Calls detected as nested and clamped to one attempt.
	pub Nested: u64,

	/// Total backoff delay waited, in milliseconds.
	pub BackoffWaitMillis: u64,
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
		Attempt: u32,

		/// Timeout for this attempt, already clamped to remaining budget.
		Timeout: Duration,
	},

	/// Wait the bounded delay, then call `Next(None, Now)` again.
	Wait {
		/// Backoff delay, strictly smaller than the remaining budget.
		Delay: Duration,
	},

	/// Stop the loop with the terminal settlement and counters.
	Done {
		/// Terminal settlement.
		Settlement: Settlement,

		/// Final counters snapshot.
		Counters: Counters,
	},
}

/// Pure retry, budget and nesting ledger for one governed call.
#[derive(Clone, Debug)]
pub struct Governor {
	Policy: Policy,

	DeadlineMillis: u64,

	Attempts: u32,

	Waiting: bool,

	PendingWaitMillis: u64,

	Cancelled: bool,

	Counters: Counters,
}

impl Governor {
	/// Start one ledger at `NowMillis`; `ParentDeadlineMillis` marks a nested
	/// call.
	pub fn New(
		Policy: Policy,

		NowMillis: u64,

		ParentDeadlineMillis: Option<u64>,
	) -> Self {
		let mut Effective = Policy;

		let mut DeadlineMillis =
			NowMillis.saturating_add(Millis(Policy.TotalBudget));

		let mut Counters = Counters { Submitted: 1, ..Counters::default() };

		if let Some(Parent) = ParentDeadlineMillis {
			DeadlineMillis = DeadlineMillis.min(Parent);

			Effective.MaxAttempts = 1;

			Effective.BackoffBase = Duration::ZERO;

			Effective.BackoffMaximum = Duration::ZERO;

			Counters.Nested = 1;
		}

		Self {
			Policy: Effective,

			DeadlineMillis,

			Attempts: 0,

			Waiting: false,

			PendingWaitMillis: 0,

			Cancelled: false,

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

		LastOutcome: Option<AttemptOutcome>,

		NowMillis: u64,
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
			Attempt: self.Attempts,

			Timeout: Duration::from_millis(Timeout),
		}
	}

	/// Record the terminal settlement and snapshot the counters.
	fn Finish(&mut self, Settlement: Settlement) -> Decision {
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

		Decision::Done { Settlement, Counters: self.Counters }
	}
}

/// Whole milliseconds, saturating at `u64::MAX`.
fn Millis(Value: Duration) -> u64 {
	Value.as_millis().min(u64::MAX as u128) as u64
}

/// Clamp a narrowing duration override to `1ms..=Maximum`.
fn Clamp_Duration(Value: Duration, Maximum: Duration) -> Duration {
	Value.max(Duration::from_millis(1)).min(Maximum)
}
