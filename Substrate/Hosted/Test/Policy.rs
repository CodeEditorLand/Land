//! # Hosted::Test::Policy: retry count, budget exhaustion, nested clamping and cancellation gates
//!
//! ## Contract
//!
//! - `Governor` MUST retry transient failures with the shared exponential
//!   backoff and report exact attempt/retry counters.
//! - `Governor` MUST settle `BudgetExhausted` when hanging attempts and backoff
//!   spend the total budget, clamping the last attempt timeout to the remaining
//!   budget.
//! - A nested `Governor` MUST share the parent deadline, run at most one
//!   attempt and perform zero backoff, so nested retries cannot multiply.
//! - `Cancel` MUST win over a reported outcome and stop a pending backoff wait
//!   without counting the skipped wait.
//! - `Policy::Resolve` MUST expose one bounded default per operation class and
//!   `Narrow` MUST clamp overrides instead of widening them.
//! - `RetryPolicy` MUST clamp attempts to `1..=16`, default to `none()`, keep
//!   fixed and deterministic exponential `backoff_for_attempt` schedules,
//!   report `max_backoff`, and carry the `best_effort` flag without changing
//!   attempts or backoff.
//! - `Operation_Classes` MUST be the single authored timeout/retry table:
//!   `Class_Ceilings` reads its shared rows and `Policy::Resolve` reads
//!   `Class_Ceilings`, so budgets and backoff values cannot drift from the
//!   operation-class rows projected by `Maintain.DecisionPolicy`.
//!
//! ## Limits
//!
//! - Pure ledger tests only: no wall clock, sleep or Tokio runtime; caller
//!   wiring owns the actual timer and cancellation select.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::time::Duration;

use Hosted::{
	Backoff::Policy::*,
	Execution::BestEffort::RetryPolicy::RetryPolicy,
	Time::{Clock::Clock, Manual_Clock::Manual_Clock},
};

/// Shorthand for millisecond durations.
fn Ms(Value: u64) -> Duration { Duration::from_millis(Value) }

#[test]
fn Retries_Transient_Failure_With_Bounded_Backoff() {
	let Policy = Policy {
		Class: OperationClass::Activation,

		TotalBudget: Ms(1_000),

		AttemptTimeout: Ms(100),

		MaxAttempts: 3,

		BackoffBase: Ms(10),

		BackoffMaximum: Ms(20),
	};

	let mut Ledger = Governor::New(Policy, 0, None);

	assert_eq!(
		Ledger.Next(None, 0),
		Decision::Run { Attempt: 1, Timeout: Ms(100) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::Failed), 0),
		Decision::Wait { Delay: Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 10),
		Decision::Run { Attempt: 2, Timeout: Ms(100) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::Failed), 10),
		Decision::Wait { Delay: Ms(20) }
	);

	assert_eq!(
		Ledger.Next(None, 30),
		Decision::Run { Attempt: 3, Timeout: Ms(100) }
	);

	match Ledger.Next(Some(AttemptOutcome::Completed), 30) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::Succeeded);

			assert_eq!(Counters.Attempts, 3);

			assert_eq!(Counters.Retries, 2);

			assert_eq!(Counters.Succeeded, 1);

			assert_eq!(Counters.Failed, 0);

			assert_eq!(Counters.TimedOut, 0);

			assert_eq!(Counters.BackoffWaitMillis, 30);

			assert_eq!(Counters.Nested, 0);

			assert_eq!(Counters.Submitted, 1);
		},

		Other => panic!("expected success settlement, got {Other:?}"),
	}
}

#[test]
fn Budget_Exhaustion_Bounds_Hanging_Attempts() {
	let Policy = Policy {
		Class: OperationClass::Background,

		TotalBudget: Ms(100),

		AttemptTimeout: Ms(30),

		MaxAttempts: 4,

		BackoffBase: Ms(10),

		BackoffMaximum: Ms(10),
	};

	let mut Ledger = Governor::New(Policy, 0, None);

	assert_eq!(
		Ledger.Next(None, 0),
		Decision::Run { Attempt: 1, Timeout: Ms(30) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), 30),
		Decision::Wait { Delay: Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 40),
		Decision::Run { Attempt: 2, Timeout: Ms(30) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), 70),
		Decision::Wait { Delay: Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 80),
		Decision::Run { Attempt: 3, Timeout: Ms(20) }
	);

	match Ledger.Next(Some(AttemptOutcome::TimedOut), 100) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::BudgetExhausted);

			assert_eq!(Counters.Attempts, 3);

			assert_eq!(Counters.Retries, 2);

			assert_eq!(Counters.TimedOut, 2);

			assert_eq!(Counters.BudgetExhausted, 1);

			assert_eq!(Counters.Failed, 0);

			assert_eq!(Counters.BackoffWaitMillis, 20);
		},

		Other => panic!("expected budget exhaustion, got {Other:?}"),
	}
}

#[test]
fn Nested_Retry_Clamped_To_One_Attempt_And_Parent_Deadline() {
	let OuterPolicy = Policy {
		Class: OperationClass::Activation,

		TotalBudget: Ms(500),

		AttemptTimeout: Ms(200),

		MaxAttempts: 2,

		BackoffBase: Ms(10),

		BackoffMaximum: Ms(10),
	};

	let InnerPolicy = Policy {
		Class: OperationClass::Background,

		TotalBudget: Ms(1_000),

		AttemptTimeout: Ms(100),

		MaxAttempts: 4,

		BackoffBase: Ms(100),

		BackoffMaximum: Ms(2_000),
	};

	let mut Outer = Governor::New(OuterPolicy, 0, None);

	assert_eq!(
		Outer.Next(None, 0),
		Decision::Run { Attempt: 1, Timeout: Ms(200) }
	);

	let mut InnerAttempts = 0;

	for (OuterAttempt, OuterNow) in [(1u32, 0u64), (2, 10)] {
		let mut Inner =
			Governor::New(InnerPolicy, OuterNow, Some(Outer.Deadline_Millis()));

		assert_eq!(Inner.Deadline_Millis(), 500);

		match Inner.Next(None, OuterNow) {
			Decision::Run { Attempt, Timeout } => {
				assert_eq!(Attempt, 1);

				assert_eq!(Timeout, Ms(100));

				InnerAttempts += 1;
			},

			Other => panic!("nested call must run once, got {Other:?}"),
		}

		match Inner.Next(Some(AttemptOutcome::Failed), OuterNow) {
			Decision::Done { Settlement, Counters } => {
				assert_eq!(Settlement, Settlement::Failed);

				assert_eq!(Counters.Attempts, 1);

				assert_eq!(Counters.Retries, 0);

				assert_eq!(Counters.Nested, 1);

				assert_eq!(Counters.Failed, 1);

				assert_eq!(Counters.BackoffWaitMillis, 0);
			},

			Other => {
				panic!("nested call must not retry or wait, got {Other:?}")
			},
		}

		match Outer.Next(Some(AttemptOutcome::Failed), OuterNow) {
			Decision::Wait { Delay } if OuterAttempt == 1 => {
				assert_eq!(Delay, Ms(10))
			},

			Decision::Run { Attempt, Timeout } if OuterAttempt == 1 => {
				assert_eq!(Attempt, 2);

				assert_eq!(Timeout, Ms(200));
			},

			Decision::Done { Settlement, Counters } if OuterAttempt == 2 => {
				assert_eq!(Settlement, Settlement::Failed);

				assert_eq!(Counters.Attempts, 2);

				assert_eq!(Counters.Retries, 1);

				assert_eq!(Counters.Failed, 1);
			},

			Other => {
				panic!(
					"unexpected outer transition on attempt {OuterAttempt}: {Other:?}"
				)
			},
		}

		if OuterAttempt == 1 {
			assert_eq!(
				Outer.Next(None, OuterNow + 10),
				Decision::Run { Attempt: 2, Timeout: Ms(200) }
			);
		}
	}

	assert_eq!(InnerAttempts, 2);

	let mut NearDeadline = Governor::New(InnerPolicy, 490, Some(500));

	assert_eq!(
		NearDeadline.Next(None, 490),
		Decision::Run { Attempt: 1, Timeout: Ms(10) }
	);

	match NearDeadline.Next(Some(AttemptOutcome::TimedOut), 500) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::BudgetExhausted);

			assert_eq!(Counters.Nested, 1);

			assert_eq!(Counters.TimedOut, 0);

			assert_eq!(Counters.BudgetExhausted, 1);

			assert_eq!(Counters.Attempts, 1);
		},

		Other => panic!("expected nested budget exhaustion, got {Other:?}"),
	}

	let mut Expired = Governor::New(InnerPolicy, 500, Some(500));

	match Expired.Next(None, 500) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::BudgetExhausted);

			assert_eq!(Counters.Attempts, 0);

			assert_eq!(Counters.Nested, 1);
		},

		Other => panic!("expired nested call must not start, got {Other:?}"),
	}
}

#[test]
fn Cancellation_Stops_Attempts_And_Waits() {
	let Policy = Policy::Resolve(OperationClass::Interactive);

	let mut Ledger = Governor::New(Policy, 0, None);

	assert!(matches!(Ledger.Next(None, 0), Decision::Run { .. }));

	Ledger.Cancel();

	match Ledger.Next(Some(AttemptOutcome::Completed), 0) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::Cancelled);

			assert_eq!(Counters.Attempts, 1);

			assert_eq!(Counters.Cancelled, 1);

			assert_eq!(Counters.Succeeded, 0);

			assert_eq!(Counters.Failed, 0);
		},

		Other => panic!("cancellation must win over completion, got {Other:?}"),
	}

	let WaitPolicy = Policy {
		Class: OperationClass::Activation,

		TotalBudget: Ms(1_000),

		AttemptTimeout: Ms(100),

		MaxAttempts: 3,

		BackoffBase: Ms(100),

		BackoffMaximum: Ms(100),
	};

	let mut Waiting = Governor::New(WaitPolicy, 0, None);

	assert!(matches!(Waiting.Next(None, 0), Decision::Run { .. }));

	assert_eq!(
		Waiting.Next(Some(AttemptOutcome::Failed), 0),
		Decision::Wait { Delay: Ms(100) }
	);

	Waiting.Cancel();

	match Waiting.Next(None, 100) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::Cancelled);

			assert_eq!(Counters.Attempts, 1);

			assert_eq!(Counters.Retries, 0);

			assert_eq!(Counters.Cancelled, 1);

			assert_eq!(Counters.BackoffWaitMillis, 0);
		},

		Other => panic!("cancellation must stop backoff wait, got {Other:?}"),
	}
}

#[test]
fn Resolve_Classes_Have_Bounded_Defaults_And_Narrow_Clamps() {
	let Interactive = Policy::Resolve(OperationClass::Interactive);

	assert_eq!(Interactive.TotalBudget, Ms(15_000));

	assert_eq!(Interactive.AttemptTimeout, Ms(5_000));

	assert_eq!(Interactive.MaxAttempts, 2);

	let Activation = Policy::Resolve(OperationClass::Activation);

	assert_eq!(Activation.TotalBudget, Ms(20_000));

	assert_eq!(Activation.AttemptTimeout, Ms(10_000));

	assert_eq!(Activation.MaxAttempts, 3);

	let Background = Policy::Resolve(OperationClass::Background);

	assert_eq!(Background.TotalBudget, Ms(120_000));

	assert_eq!(Background.AttemptTimeout, Ms(15_000));

	assert_eq!(Background.MaxAttempts, 4);

	let Stream = Policy::Resolve(OperationClass::Stream);

	assert_eq!(Stream.TotalBudget, Ms(300_000));

	assert_eq!(Stream.AttemptTimeout, Ms(300_000));

	assert_eq!(Stream.MaxAttempts, 1);

	assert_eq!(
		Interactive.Narrow(Some(Ms(999_999)), Some(Ms(999_999)), Some(99)),
		Interactive
	);

	assert_eq!(
		Activation.Narrow(Some(Ms(500)), Some(Ms(250)), Some(2)),
		Policy {
			TotalBudget: Ms(500),

			AttemptTimeout: Ms(250),

			MaxAttempts: 2,

			..Activation
		}
	);

	let Clamped = Activation.Narrow(Some(Ms(40)), Some(Ms(1_000)), Some(1));

	assert_eq!(Clamped.TotalBudget, Ms(40));

	assert_eq!(Clamped.AttemptTimeout, Ms(40));

	assert_eq!(Clamped.MaxAttempts, 1);

	assert_eq!(Interactive.Backoff(1), Ms(25));

	assert_eq!(Interactive.Backoff(2), Ms(50));

	assert_eq!(Interactive.Backoff(3), Ms(100));

	assert_eq!(Interactive.Backoff(4), Ms(100));

	assert_eq!(Background.Backoff(1), Ms(100));

	assert_eq!(Background.Backoff(5), Ms(1_600));

	assert_eq!(Background.Backoff(10), Ms(2_000));

	assert_eq!(Stream.Backoff(1), Duration::ZERO);
}

#[test]
fn Retry_Policy_Clamps_Defaults_Backoff_And_Best_Effort() {
	let Base = Duration::from_millis(10);

	let Maximum = Duration::from_millis(35);

	// Attempt budgets clamp to 1..=16 across every constructor; none() and
	// Default are a single attempt with no backoff.
	assert_eq!(RetryPolicy::new(0).max_attempts(), 1);

	assert_eq!(
		RetryPolicy::with_backoff(0, Duration::from_millis(1)).max_attempts(),
		1
	);

	assert_eq!(RetryPolicy::none().max_attempts(), 1);

	assert_eq!(RetryPolicy::default(), RetryPolicy::none());

	assert_eq!(RetryPolicy::new(16).max_attempts(), 16);

	assert_eq!(RetryPolicy::new(u32::MAX).max_attempts(), 16);

	assert_eq!(
		RetryPolicy::with_exponential_backoff(0, Base, Maximum).max_attempts(),
		1
	);

	assert_eq!(
		RetryPolicy::with_exponential_backoff(1_000, Base, Maximum)
			.max_attempts(),
		16
	);

	assert_eq!(RetryPolicy::none().backoff(), Duration::ZERO);

	assert_eq!(RetryPolicy::none().max_backoff(), Duration::ZERO);

	assert!(!RetryPolicy::none().is_best_effort());

	assert_eq!(
		RetryPolicy::with_backoff(2, Duration::from_millis(5)).backoff(),
		Duration::from_millis(5)
	);

	// An exponential policy keeps the base and maximum delays, exposes the
	// clamped bound, and does not set best_effort.
	let Policy = RetryPolicy::with_exponential_backoff(100, Base, Maximum);

	assert_eq!(Policy.max_attempts(), 16);

	assert_eq!(Policy.backoff(), Base);

	assert_eq!(Policy.max_backoff(), Maximum);

	assert!(!Policy.is_best_effort());

	// The best-effort flag is metadata only: it does not change attempts,
	// backoff or max_backoff.
	let BestEffort = Policy.best_effort();

	assert!(BestEffort.is_best_effort());

	assert_eq!(BestEffort.max_attempts(), Policy.max_attempts());

	assert_eq!(BestEffort.backoff(), Base);

	assert_eq!(BestEffort.max_backoff(), Maximum);

	assert!(RetryPolicy::new(2).best_effort().is_best_effort());

	// The first retry waits the base delay, then the delay doubles and is
	// clamped to the maximum.
	assert_eq!(Policy.backoff_for_attempt(1), Base);

	assert_eq!(Policy.backoff_for_attempt(2), Duration::from_millis(20));

	assert_eq!(Policy.backoff_for_attempt(3), Maximum);

	assert_eq!(Policy.backoff_for_attempt(4), Maximum);

	assert_eq!(Policy.backoff_for_attempt(u32::MAX), Maximum);

	// The schedule is exactly Hosted::Backoff::Exponential arithmetic and is
	// deterministic: repeated evaluation returns the same delay (no jitter).
	for Attempt in [1u32, 2, 3, 4, 30, 31, u32::MAX] {
		assert_eq!(
			Policy.backoff_for_attempt(Attempt),
			Hosted::Backoff::Exponential::Fn(
				Attempt.saturating_sub(1),
				Base,
				Maximum,
			)
		);

		assert_eq!(
			Policy.backoff_for_attempt(Attempt),
			Policy.backoff_for_attempt(Attempt)
		);
	}

	// Total edge cases delegated to Hosted::Backoff::Exponential: zero base
	// or maximum sleeps zero; a base at or above the maximum sleeps the
	// maximum.
	assert_eq!(
		RetryPolicy::with_exponential_backoff(3, Duration::ZERO, Maximum)
			.backoff_for_attempt(2),
		Duration::ZERO
	);

	assert_eq!(
		RetryPolicy::with_exponential_backoff(3, Base, Duration::ZERO)
			.backoff_for_attempt(2),
		Duration::ZERO
	);

	assert_eq!(
		RetryPolicy::with_exponential_backoff(3, Maximum, Base)
			.backoff_for_attempt(1),
		Base
	);

	// A fixed policy keeps its fixed delay for every attempt and reports it as
	// the maximum.
	let Fixed = RetryPolicy::with_backoff(4, Base);

	assert_eq!(Fixed.max_attempts(), 4);

	assert_eq!(Fixed.backoff(), Base);

	assert_eq!(Fixed.max_backoff(), Base);

	assert_eq!(Fixed.backoff_for_attempt(1), Base);

	assert_eq!(Fixed.backoff_for_attempt(6), Base);

	assert_eq!(Fixed.backoff_for_attempt(7), Base);
}

#[test]
fn Authored_Operation_Classes_Back_Class_Ceilings() {
	assert_eq!(Operation_Classes.len(), 23);

	let mut Classes: Vec<&str> =
		Operation_Classes.iter().map(|Each| Each.Class).collect();

	Classes.sort_unstable();

	let Before = Classes.len();

	Classes.dedup();

	assert_eq!(Classes.len(), Before, "duplicate operation class");

	for Each in Operation_Classes {
		assert!(Each.Timeout_Milliseconds > 0 || Each.Retry_Milliseconds > 0);

		assert!(!Each.Reason.trim().is_empty());
	}

	assert_eq!(Class_Ceilings.len(), 4);

	for Class in [
		OperationClass::Interactive,
		OperationClass::Activation,
		OperationClass::Background,
		OperationClass::Stream,
	] {
		assert_eq!(
			Class_Ceilings.iter().filter(|Each| Each.Class == Class).count(),
			1,
			"one authored ceiling per class"
		);

		let Resolved = Policy::Resolve(Class);

		let Ceiling = Class_Ceilings
			.iter()
			.find(|Each| Each.Class == Class)
			.expect("ceiling");

		assert_eq!(Resolved.TotalBudget, Ms(Ceiling.Total_Budget_Milliseconds));

		assert_eq!(
			Resolved.AttemptTimeout,
			Ms(Ceiling.Attempt_Timeout_Milliseconds)
		);

		assert_eq!(Resolved.MaxAttempts, Ceiling.Max_Attempts);

		assert_eq!(Resolved.BackoffBase, Ms(Ceiling.Backoff_Base_Milliseconds));

		assert_eq!(
			Resolved.BackoffMaximum,
			Ms(Ceiling.Backoff_Maximum_Milliseconds)
		);
	}

	let Timeout = |Class: &str| {
		Operation_Classes
			.iter()
			.find(|Each| Each.Class == Class)
			.expect("operation class row")
			.Timeout_Milliseconds
	};

	let Retry = |Class: &str| {
		Operation_Classes
			.iter()
			.find(|Each| Each.Class == Class)
			.expect("operation class row")
			.Retry_Milliseconds
	};

	assert_eq!(Timeout("Rpc.Request"), 15_000);

	assert_eq!(Timeout("Rpc.Notification"), 5_000);

	assert_eq!(Retry("Rpc.ReactorBestEffort.Backoff"), 25);

	assert_eq!(Retry("Telemetry.RetryBase"), 100);

	assert_eq!(Retry("Telemetry.RetryCap"), 2_000);

	assert_eq!(Timeout("Relay.Request"), 5_000);

	assert_eq!(Timeout("Relay.ShowMessage"), 300_000);

	assert_eq!(Timeout("Relay.Activation"), 30_000);

	assert_eq!(Retry("Relay.RetryBase"), 20);

	assert_eq!(Retry("Relay.RetryCap"), 200);

	assert_eq!(
		Operation_Timeout_Milliseconds("Rpc.Request"),
		Timeout("Rpc.Request")
	);

	assert_eq!(Operation_Timeout_Milliseconds("Document.MissingRetry"), 400);

	assert_eq!(Operation_Retry_Milliseconds("Document.MissingRetry"), 80);

	assert_eq!(Operation_Timeout_Milliseconds("Relay.ShowMessage"), 300_000);

	assert_eq!(Operation_Retry_Milliseconds("Relay.RetryCap"), 200);

	assert_eq!(
		Operation_Retry_Milliseconds("Bridge.WiringRetry"),
		Retry("Bridge.WiringRetry")
	);

	let Interactive = Class_Ceilings
		.iter()
		.find(|Each| Each.Class == OperationClass::Interactive)
		.expect("interactive ceiling");

	assert_eq!(Interactive.Total_Budget_Milliseconds, Timeout("Rpc.Request"));

	assert_eq!(
		Interactive.Attempt_Timeout_Milliseconds,
		Timeout("Rpc.Notification")
	);

	assert_eq!(
		Interactive.Backoff_Base_Milliseconds,
		Retry("Rpc.ReactorBestEffort.Backoff")
	);

	assert_eq!(
		Interactive.Backoff_Maximum_Milliseconds,
		Retry("Telemetry.RetryBase")
	);

	let Background = Class_Ceilings
		.iter()
		.find(|Each| Each.Class == OperationClass::Background)
		.expect("background ceiling");

	assert_eq!(Background.Attempt_Timeout_Milliseconds, Timeout("Rpc.Request"));

	assert_eq!(
		Background.Backoff_Base_Milliseconds,
		Retry("Telemetry.RetryBase")
	);

	assert_eq!(
		Background.Backoff_Maximum_Milliseconds,
		Retry("Telemetry.RetryCap")
	);

	let Activation = Class_Ceilings
		.iter()
		.find(|Each| Each.Class == OperationClass::Activation)
		.expect("activation ceiling");

	assert_eq!(
		Activation.Backoff_Base_Milliseconds,
		Retry("Telemetry.RetryBase")
	);
}

#[test]
fn Manual_Clock_Drives_Governor_Deadline_And_Wall_Jump_Does_Not_Extend_It() {
	let Clock = Manual_Clock::New(1_700_000_000_000);

	let Policy = Policy {
		Class: OperationClass::Activation,

		TotalBudget: Ms(100),

		AttemptTimeout: Ms(60),

		MaxAttempts: 3,

		BackoffBase: Ms(10),

		BackoffMaximum: Ms(10),
	};

	let mut Ledger = Governor::New(Policy, Clock.Uptime_Millis(), None);

	assert_eq!(
		Ledger.Next(None, Clock.Uptime_Millis()),
		Decision::Run { Attempt: 1, Timeout: Ms(60) }
	);

	Clock.Advance_Millis(40);

	assert!(!Clock.Expired(Duration::from_millis(100)));

	assert_eq!(Clock.Remaining(Duration::from_millis(100)), Ms(60));

	// A backward wall-clock jump must not move the monotonic budget.
	Clock.Set_Wall_Millis(0);

	assert_eq!(Clock.Uptime_Millis(), 40);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), Clock.Uptime_Millis()),
		Decision::Wait { Delay: Ms(10) }
	);

	Clock.Advance_Millis(10);

	assert_eq!(
		Ledger.Next(None, Clock.Uptime_Millis()),
		Decision::Run { Attempt: 2, Timeout: Ms(50) }
	);

	Clock.Advance_Millis(50);

	assert!(Clock.Expired(Duration::from_millis(100)));

	assert_eq!(Clock.Remaining(Duration::from_millis(100)), Duration::ZERO);

	match Ledger.Next(Some(AttemptOutcome::TimedOut), Clock.Uptime_Millis()) {
		Decision::Done { Settlement, Counters } => {
			assert_eq!(Settlement, Settlement::BudgetExhausted);

			assert_eq!(Counters.Attempts, 2);

			assert_eq!(Counters.TimedOut, 1);

			assert_eq!(Counters.BudgetExhausted, 1);

			assert_eq!(Counters.BackoffWaitMillis, 10);
		},

		Other => panic!("expected budget exhaustion, got {Other:?}"),
	}
}

mod Recovery {
	use std::time::Duration;

	use Hosted::{
		Backoff::Policy::Policy as Backoff_Policy,
		ErrorTaxonomy,
		Execution::{
			BestEffort::{Outcome::Outcome as BestEffort_Outcome, OutcomeKind::OutcomeKind},
			Recovery::{
				Action::Action,
				Decision::Decide,
				Failure_Class::Failure_Class,
				Idempotency::Idempotency,
				Jitter::Jitter,
				OperationClass::OperationClass,
				Policies::Policies,
				Policy::Policy,
				Retryability::Retryability,
			},
		},
	};

	fn Ms(Value: u64) -> Duration { Duration::from_millis(Value) }

	#[test]
	fn One_Policy_Per_Class_And_All_Actions_Represented() {
		assert_eq!(Policies.len(), OperationClass::ALL.len());

		for (Index, Class) in OperationClass::ALL.iter().enumerate() {
			assert_eq!(Policies[Index].Class, *Class);

			let Resolved = Policy::Resolve(*Class);

			assert_eq!(Resolved.Class, *Class);

			assert_eq!(
				Resolved.Budget,
				Backoff_Policy::Resolve(Policies[Index].Backoff_Class)
			);

			assert!(
				ErrorTaxonomy::Lookup::Find::Fn(
					Policies[Index].Diagnostic_Code
				)
				.is_some(),
				"{}",
				Policies[Index].Diagnostic_Code
			);

			if Policies[Index].Action != Action::Retry {
				assert_eq!(Policies[Index].Exhausted, Policies[Index].Action);
			}

			if !Policies[Index].Fallback_Route.is_empty() {
				assert!(
					Policies[Index].Action == Action::Fallback
						|| Policies[Index].Exhausted == Action::Fallback
				);
			}
		}

		for Each in Action::ALL.iter().copied() {
			assert!(Policies.iter().any(|Row| Row.Action == Each), "{Each:?}");
		}

		assert_eq!(Action::ALL.len(), 6);

		for (Index, Each) in Action::ALL.iter().enumerate() {
			assert_eq!(Each.index(), Index);

			assert!(!Each.as_str().is_empty());
		}
	}

	#[test]
	fn Idempotent_Retry_Uses_Shared_Backoff_And_Budget() {
		let Policy = Policy::Resolve(OperationClass::File_Read);

		assert_eq!(Policy.Action, Action::Retry);

		assert_eq!(Policy.Idempotency, Idempotency::Idempotent);

		assert_eq!(Policy.Jitter, Jitter::None);

		assert_eq!(Policy.Max_Attempts(), Policy.Budget.MaxAttempts);

		let Delay = Policy.Delay(1, 42);

		assert_eq!(Delay, Policy.Budget.Backoff(1));

		let Decision =
			Decide(&Policy, Failure_Class::Transient, 1, Ms(120_000), 42);

		assert_eq!(Decision.Action, Action::Retry);

		assert_eq!(Decision.Delay, Some(Delay));

		assert!(Decision.Retry_Available);

		assert_eq!(Decision.Attempts_Used, 1);

		assert_eq!(Decision.Diagnostic_Code, "common.filesystem.io");
	}

	#[test]
	fn Non_Idempotent_Class_Only_Retries_Not_Committed_Failures() {
		let Policy = Policy::Resolve(OperationClass::IPC_Request);

		assert_eq!(Policy.Action, Action::Retry);

		assert_eq!(Policy.Idempotency, Idempotency::Not_Idempotent);

		assert_eq!(Policy.Exhausted, Action::Report);

		let Transient =
			Decide(&Policy, Failure_Class::Transient, 1, Ms(15_000), 7);

		assert_eq!(Transient.Action, Action::Report);

		assert_eq!(Transient.Delay, None);

		assert!(!Transient.Retry_Available);

		let Timeout = Decide(&Policy, Failure_Class::Timeout, 1, Ms(15_000), 7);

		assert_eq!(Timeout.Action, Action::Report);

		assert_eq!(Timeout.Diagnostic_Code, "common.transport.timeout");

		let Not_Committed =
			Decide(&Policy, Failure_Class::Not_Committed, 1, Ms(15_000), 7);

		assert_eq!(Not_Committed.Action, Action::Retry);

		assert_eq!(Not_Committed.Delay, Some(Policy.Delay(1, 7)));

		let Cancelled =
			Decide(&Policy, Failure_Class::Cancelled, 1, Ms(15_000), 7);

		assert_eq!(Cancelled.Action, Action::Refuse);

		assert_eq!(Cancelled.Diagnostic_Code, "common.transport.cancelled");

		assert_eq!(Cancelled.Delay, None);
	}

	#[test]
	fn Budget_Exhaustion_And_Remaining_Budget_Take_Exhausted_Action() {
		let Policy = Policy::Resolve(OperationClass::File_Read);

		let Exhausted = Decide(
			&Policy,
			Failure_Class::Transient,
			Policy.Max_Attempts(),
			Ms(120_000),
			1,
		);

		assert_eq!(Exhausted.Action, Action::Report);

		assert_eq!(Exhausted.Delay, None);

		assert!(!Exhausted.Retry_Available);

		let Tight =
			Decide(&Policy, Failure_Class::Transient, 1, Policy.Delay(1, 1), 1);

		assert_eq!(Tight.Action, Action::Report);

		assert_eq!(Tight.Delay, None);

		let Permanent =
			Decide(&Policy, Failure_Class::Permanent, 1, Ms(120_000), 1);

		assert_eq!(Permanent.Action, Action::Report);

		assert_eq!(Permanent.Delay, None);
	}

	#[test]
	fn Jitter_Is_Deterministic_And_Bounded() {
		let Base = Ms(200);

		assert_eq!(Jitter::None.Apply(Base, 1, 9), Base);

		let Full = Jitter::Full.Apply(Base, 1, 9);

		assert!(Full <= Base);

		assert_eq!(Full, Jitter::Full.Apply(Base, 1, 9));

		let Equal = Jitter::Equal.Apply(Base, 1, 9);

		assert!(Equal >= Base / 2);

		assert!(Equal <= Base);

		assert_eq!(Equal, Jitter::Equal.Apply(Base, 1, 9));

		assert!(
			(0..64u64).any(|Seed| Jitter::Full.Apply(Base, 1, Seed) != Full)
		);

		let Probe = Policy::Resolve(OperationClass::Readiness_Probe);

		assert_eq!(Probe.Jitter, Jitter::Equal);

		let Base = Probe.Budget.Backoff(1);

		let Delay = Probe.Delay(1, 9);

		assert!(Delay >= Base / 2 && Delay <= Base);

		assert_eq!(Delay, Probe.Delay(1, 9));
	}

	#[test]
	fn Best_Effort_Outcome_Decisions_Have_One_Owner() {
		use Hosted::Execution::Recovery::Outcome as Recovery_Outcome;

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Delivered), "accepted");

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Queued), "accepted");

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Degraded), "degraded");

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Dropped), "dropped");

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Skipped), "skipped");

		assert_eq!(Recovery_Outcome::Label(OutcomeKind::Failed), "error");

		let Queued: BestEffort_Outcome<()> = BestEffort_Outcome::queued(());

		let Delivered: BestEffort_Outcome<()> =
			BestEffort_Outcome::delivered(());

		let Degraded: BestEffort_Outcome<()> =
			BestEffort_Outcome::degraded((), "fallback route");

		let Dropped: BestEffort_Outcome<()> =
			BestEffort_Outcome::dropped("lane full");

		let Skipped: BestEffort_Outcome<()> =
			BestEffort_Outcome::skipped("disabled");

		let Failed: BestEffort_Outcome<()> =
			BestEffort_Outcome::failed("boom", 2);

		assert!(Recovery_Outcome::Describe(&Queued).is_none());

		assert!(Recovery_Outcome::Describe(&Delivered).is_none());

		assert_eq!(
			Recovery_Outcome::Describe(&Degraded).as_deref(),
			Some("fallback route (kind=degraded)")
		);

		assert_eq!(
			Recovery_Outcome::Describe(&Dropped).as_deref(),
			Some("lane full (kind=dropped)")
		);

		assert_eq!(
			Recovery_Outcome::Describe(&Skipped).as_deref(),
			Some("disabled (kind=skipped)")
		);

		assert_eq!(
			Recovery_Outcome::Describe(&Failed).as_deref(),
			Some("boom (kind=failed)")
		);

		assert!(
			Recovery_Outcome::Failure_Detail(&Queued, "fallback").is_none()
		);

		assert_eq!(
			Recovery_Outcome::Failure_Detail(&Degraded, "fallback").as_deref(),
			Some("fallback route")
		);

		assert_eq!(
			Recovery_Outcome::Failure_Detail(&Failed, "fallback").as_deref(),
			Some("boom")
		);

		assert_eq!(Recovery_Outcome::Classify(OutcomeKind::Delivered), None);

		assert_eq!(Recovery_Outcome::Classify(OutcomeKind::Queued), None);

		assert_eq!(
			Recovery_Outcome::Classify(OutcomeKind::Degraded),
			Some(Failure_Class::Transient)
		);

		assert_eq!(
			Recovery_Outcome::Classify(OutcomeKind::Skipped),
			Some(Failure_Class::Permanent)
		);

		assert_eq!(
			Recovery_Outcome::Classify(OutcomeKind::Dropped),
			Some(Failure_Class::Overloaded)
		);

		assert_eq!(
			Recovery_Outcome::Classify(OutcomeKind::Failed),
			Some(Failure_Class::Internal)
		);

		let Long = "é".repeat(200);

		let Bounded = Recovery_Outcome::Describe_Bounded(
			&BestEffort_Outcome::degraded((), Long),
			160,
		)
		.expect("degraded outcome must be described");

		assert!(Bounded.ends_with(" (kind=degraded)"));

		let Prefix = Bounded.trim_end_matches(" (kind=degraded)");

		assert!(Prefix.len() <= 160);

		assert!(Prefix.chars().all(|Each| Each == 'é'));

		let Clipped = Recovery_Outcome::Describe_Clipped(
			&BestEffort_Outcome::failed("é".repeat(160), 1),
			160,
		)
		.expect("failed outcome must be described");

		assert!(Clipped.ends_with("… (kind=failed)"));

		let Body = Clipped
			.strip_suffix(" (kind=failed)")
			.and_then(|Text| Text.strip_suffix('…'))
			.expect("clipped body keeps the ellipsis");

		assert!(Body.len() <= 160);

		assert!(Body.chars().all(|Each| Each == 'é'));
	}

	#[test]
	fn IO_And_Taxonomy_Failures_Classify_Without_Panicking() {
		assert_eq!(
			Failure_Class::Of_IO(&std::io::Error::new(
				std::io::ErrorKind::TimedOut,
				"t"
			)),
			Failure_Class::Timeout
		);

		assert_eq!(
			Failure_Class::Of_IO(&std::io::Error::new(
				std::io::ErrorKind::ConnectionReset,
				"r"
			)),
			Failure_Class::Transient
		);

		assert_eq!(
			Failure_Class::Of_IO(&std::io::Error::new(
				std::io::ErrorKind::NotFound,
				"n"
			)),
			Failure_Class::Permanent
		);

		assert_eq!(
			Failure_Class::Of_IO(&std::io::Error::new(
				std::io::ErrorKind::InvalidInput,
				"i"
			)),
			Failure_Class::Permanent
		);

		for Entry in ErrorTaxonomy::Entry::Table::Const {
			let Class = Failure_Class::Of_Code(Entry.Code);

			assert!(Failure_Class::ALL.contains(&Class), "{}", Entry.Code);
		}

		assert_eq!(
			Failure_Class::Of_Code("common.transport.timeout"),
			Failure_Class::Timeout
		);

		assert_eq!(
			Failure_Class::Of_Code("common.transport.cancelled"),
			Failure_Class::Cancelled
		);

		assert_eq!(
			Failure_Class::Of_Code("common.transport.unavailable"),
			Failure_Class::Transient
		);

		assert_eq!(
			Failure_Class::Of_Code("common.filesystem.not-found"),
			Failure_Class::Permanent
		);

		assert_eq!(
			Failure_Class::Of_Code("common.internal.unknown"),
			Failure_Class::Internal
		);

		assert_eq!(
			Failure_Class::Of_Code("common.no-such-code"),
			Failure_Class::Internal
		);
	}

	#[test]
	fn Idempotency_And_Retryability_Matrix_Is_Explicit() {
		assert!(
			Idempotency::Idempotent.allows_replay(Failure_Class::Transient)
		);

		assert!(
			!Idempotency::Not_Idempotent
				.allows_replay(Failure_Class::Transient)
		);

		assert!(
			Idempotency::Not_Idempotent
				.allows_replay(Failure_Class::Not_Committed)
		);

		for Each in Idempotency::ALL.iter().copied() {
			assert!(!Each.allows_replay(Failure_Class::Cancelled));

			assert!(!Each.allows_replay(Failure_Class::Permanent));

			assert!(!Each.allows_replay(Failure_Class::Internal));
		}

		assert_eq!(Retryability::Retryable.as_str(), "retryable");

		assert_eq!(Retryability::Permanent.as_str(), "permanent");

		for Each in Failure_Class::ALL.iter().copied() {
			assert!(!Each.as_str().is_empty());
		}
	}
}
