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
//! - `Operation_Classes` MUST be the single authored timeout/retry table:
//!   `Class_Ceilings` reads its shared rows and `Policy::Resolve` reads
//!   `Class_Ceilings`, so budgets and backoff values cannot drift from the
//!   operation-class rows projected by `Maintain.DecisionPolicy`.
//!
//! ## Limits
//!
//! - Pure ledger tests only: no wall clock, sleep or Tokio runtime; caller
//!   wiring owns the actual timer and cancellation select.

use std::time::Duration;

use Hosted::{
	Backoff::Policy::*,
	Time::{Clock, Manual_Clock},
};

/// Shorthand for millisecond durations.
fn Ms(Value:u64) -> Duration { Duration::from_millis(Value) }

#[test]
fn Retries_Transient_Failure_With_Bounded_Backoff() {
	let Policy = Policy {
		Class:OperationClass::Activation,

		TotalBudget:Ms(1_000),

		AttemptTimeout:Ms(100),

		MaxAttempts:3,

		BackoffBase:Ms(10),

		BackoffMaximum:Ms(20),
	};

	let mut Ledger = Governor::New(Policy, 0, None);

	assert_eq!(
		Ledger.Next(None, 0),
		Decision::Run { Attempt:1, Timeout:Ms(100) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::Failed), 0),
		Decision::Wait { Delay:Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 10),
		Decision::Run { Attempt:2, Timeout:Ms(100) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::Failed), 10),
		Decision::Wait { Delay:Ms(20) }
	);

	assert_eq!(
		Ledger.Next(None, 30),
		Decision::Run { Attempt:3, Timeout:Ms(100) }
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
		Class:OperationClass::Background,

		TotalBudget:Ms(100),

		AttemptTimeout:Ms(30),

		MaxAttempts:4,

		BackoffBase:Ms(10),

		BackoffMaximum:Ms(10),
	};

	let mut Ledger = Governor::New(Policy, 0, None);

	assert_eq!(
		Ledger.Next(None, 0),
		Decision::Run { Attempt:1, Timeout:Ms(30) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), 30),
		Decision::Wait { Delay:Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 40),
		Decision::Run { Attempt:2, Timeout:Ms(30) }
	);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), 70),
		Decision::Wait { Delay:Ms(10) }
	);

	assert_eq!(
		Ledger.Next(None, 80),
		Decision::Run { Attempt:3, Timeout:Ms(20) }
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
		Class:OperationClass::Activation,

		TotalBudget:Ms(500),

		AttemptTimeout:Ms(200),

		MaxAttempts:2,

		BackoffBase:Ms(10),

		BackoffMaximum:Ms(10),
	};

	let InnerPolicy = Policy {
		Class:OperationClass::Background,

		TotalBudget:Ms(1_000),

		AttemptTimeout:Ms(100),

		MaxAttempts:4,

		BackoffBase:Ms(100),

		BackoffMaximum:Ms(2_000),
	};

	let mut Outer = Governor::New(OuterPolicy, 0, None);

	assert_eq!(
		Outer.Next(None, 0),
		Decision::Run { Attempt:1, Timeout:Ms(200) }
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
				Decision::Run { Attempt:2, Timeout:Ms(200) }
			);
		}
	}

	assert_eq!(InnerAttempts, 2);

	let mut NearDeadline = Governor::New(InnerPolicy, 490, Some(500));

	assert_eq!(
		NearDeadline.Next(None, 490),
		Decision::Run { Attempt:1, Timeout:Ms(10) }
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
		Class:OperationClass::Activation,

		TotalBudget:Ms(1_000),

		AttemptTimeout:Ms(100),

		MaxAttempts:3,

		BackoffBase:Ms(100),

		BackoffMaximum:Ms(100),
	};

	let mut Waiting = Governor::New(WaitPolicy, 0, None);

	assert!(matches!(Waiting.Next(None, 0), Decision::Run { .. }));

	assert_eq!(
		Waiting.Next(Some(AttemptOutcome::Failed), 0),
		Decision::Wait { Delay:Ms(100) }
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
			TotalBudget:Ms(500),

			AttemptTimeout:Ms(250),

			MaxAttempts:2,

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
fn Authored_Operation_Classes_Back_Class_Ceilings() {
	assert_eq!(Operation_Classes.len(), 18);

	let mut Classes:Vec<&str> =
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

	let Timeout = |Class:&str| {
		Operation_Classes
			.iter()
			.find(|Each| Each.Class == Class)
			.expect("operation class row")
			.Timeout_Milliseconds
	};

	let Retry = |Class:&str| {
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

	assert_eq!(
		Operation_Timeout_Milliseconds("Rpc.Request"),
		Timeout("Rpc.Request")
	);

	assert_eq!(Operation_Timeout_Milliseconds("Document.MissingRetry"), 400);

	assert_eq!(Operation_Retry_Milliseconds("Document.MissingRetry"), 80);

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
		Class:OperationClass::Activation,

		TotalBudget:Ms(100),

		AttemptTimeout:Ms(60),

		MaxAttempts:3,

		BackoffBase:Ms(10),

		BackoffMaximum:Ms(10),
	};

	let mut Ledger = Governor::New(Policy, Clock.Uptime_Millis(), None);

	assert_eq!(
		Ledger.Next(None, Clock.Uptime_Millis()),
		Decision::Run { Attempt:1, Timeout:Ms(60) }
	);

	Clock.Advance_Millis(40);

	assert!(!Clock.Expired(Duration::from_millis(100)));

	assert_eq!(Clock.Remaining(Duration::from_millis(100)), Ms(60));

	// A backward wall-clock jump must not move the monotonic budget.
	Clock.Set_Wall_Millis(0);

	assert_eq!(Clock.Uptime_Millis(), 40);

	assert_eq!(
		Ledger.Next(Some(AttemptOutcome::TimedOut), Clock.Uptime_Millis()),
		Decision::Wait { Delay:Ms(10) }
	);

	Clock.Advance_Millis(10);

	assert_eq!(
		Ledger.Next(None, Clock.Uptime_Millis()),
		Decision::Run { Attempt:2, Timeout:Ms(50) }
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
