//! # Reactor::Test::Round::BestEffort_Degrades_Predictably: outcome, retry and counter contract
//!
//! ## Contract
//!
//! - `Attempt::run` MUST deliver on first success, retry a retryable error and
//!   then succeed, and fail with the attempt count after exhausting the bound.
//! - A non-retryable error MUST stop after one attempt; `Attempt::run` MUST
//!   honor the policy's clamped attempt bound (zero becomes one and anything
//!   over `MAX_ATTEMPTS` becomes `MAX_ATTEMPTS`).
//! - `Attempt::run` MUST honor the shared `RetryPolicy` fixed and exponential
//!   schedules within the clamped attempt bound; the canonical clamp, default,
//!   backoff and best-effort assertions are owned by `Hosted::Test::Policy`.
//! - `Attempt::run_with` MUST honour its classifier closure instead of the
//!   `Retryable` trait.
//! - `Attempt::run_with_cancellation` MUST stop a retry backoff through
//!   `Hosted::Time::Sleep::Fn` when the injected cancellation token is cancelled.
//! - `Skip::guard` and `Skip::filter` MUST turn a false condition or predicate
//!   into `Skipped` and pass a true one through as `Delivered`.
//! - `Outcome` helpers MUST classify values, details and loss; `Metrics` MUST
//!   count each outcome category and attempts, saturating at `u64::MAX`.
//!
//! ## Limits
//!
//! - In-process, single-task behavior only; backoff is exercised with zero or a
//!   few milliseconds so the suite stays fast.
//!
//! Because: predictable degradation depends on bounded attempts, explicit
//! retryability and loss-aware counters rather than unbounded retry loops.

use std::{
	sync::atomic::{AtomicU32, Ordering},
	time::Duration,
};

use ::Hosted::Execution::BestEffort::{
	Attempt::Attempt,
	Metrics::Metrics,
	Outcome::Outcome,
	OutcomeKind::OutcomeKind,
	RetryPolicy::RetryPolicy,
	Retryable::Retryable,
	Skip::Skip,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestError {
	Transient,

	Permanent,
}

impl std::fmt::Display for TestError {
	fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::Transient => formatter.write_str("transient"),

			Self::Permanent => formatter.write_str("permanent"),
		}
	}
}

impl Retryable for TestError {
	fn is_retryable(&self) -> bool { matches!(self, Self::Transient) }
}

#[tokio::test]
async fn Delivers_On_First_Success() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(RetryPolicy::new(3), |attempt| {
		calls.fetch_add(1, Ordering::SeqCst);

		async move {
			assert_eq!(attempt, 1);

			Ok::<u32, TestError>(7)
		}
	})
	.await;

	assert_eq!(attempted.outcome, Outcome::delivered(7));

	assert_eq!(attempted.attempts(), 1);

	assert_eq!(attempted.retried(), 0);

	assert_eq!(attempted.last_error, None);

	assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn Retries_Then_Succeeds_With_Backoff() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(
		RetryPolicy::with_backoff(3, Duration::from_millis(1)),
		|attempt| {
			calls.fetch_add(1, Ordering::SeqCst);

			async move {
				if attempt == 1 { Err(TestError::Transient) } else { Ok(9u32) }
			}
		},
	)
	.await;

	assert_eq!(attempted.outcome, Outcome::delivered(9));

	assert_eq!(attempted.attempts(), 2);

	assert_eq!(attempted.retried(), 1);

	assert_eq!(attempted.last_error, None);

	assert!(attempted.is_ok());

	assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn Retry_Exhaustion_Fails_With_Attempts() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(RetryPolicy::new(3), |_attempt| {
		calls.fetch_add(1, Ordering::SeqCst);

		async move { Err::<u32, TestError>(TestError::Transient) }
	})
	.await;

	assert_eq!(attempted.outcome, Outcome::failed("transient", 3));

	assert_eq!(attempted.attempts(), 3);

	assert_eq!(attempted.retried(), 2);

	assert_eq!(attempted.last_error, Some(TestError::Transient));

	assert!(!attempted.is_ok());

	assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn Cancellation_Stops_Retry_Backoff_Through_Shared_Sleep() {
	let Cancellation = Hosted::Time::Scope::Scope::New();

	Cancellation.Cancel();

	let calls = AtomicU32::new(0);

	let attempted = Attempt::run_with_cancellation(
		RetryPolicy::with_backoff(3, Duration::from_millis(30)),
		&Cancellation,
		|_error: &TestError| true,
		|_attempt| {
			calls.fetch_add(1, Ordering::SeqCst);

			async move { Err::<u32, TestError>(TestError::Transient) }
		},
	)
	.await;

	assert_eq!(attempted.outcome, Outcome::failed("transient", 1));

	assert_eq!(attempted.attempts(), 1);

	assert_eq!(attempted.last_error, Some(TestError::Transient));

	assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn Scope_Deadline_Stops_Retry_Backoff_Through_Shared_Sleep() {
	use std::sync::Arc;

	use Hosted::Time::{Manual_Clock::Manual_Clock, Scope::Scope};

	let Manual = Arc::new(Manual_Clock::New(0));

	let Cancellation = Scope::With_Clock(Manual.clone());

	Cancellation.Set_Deadline(Duration::ZERO);

	let calls = AtomicU32::new(0);

	let attempted = Attempt::run_with_cancellation(
		RetryPolicy::with_backoff(3, Duration::from_millis(30)),
		&Cancellation,
		|_error: &TestError| true,
		|_attempt| {
			calls.fetch_add(1, Ordering::SeqCst);

			async move { Err::<u32, TestError>(TestError::Transient) }
		},
	)
	.await;

	assert_eq!(attempted.outcome, Outcome::failed("transient", 1));

	assert_eq!(attempted.attempts(), 1);

	assert_eq!(attempted.last_error, Some(TestError::Transient));

	assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn Non_Retryable_Error_Stops_After_One_Attempt() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(RetryPolicy::new(5), |_attempt| {
		calls.fetch_add(1, Ordering::SeqCst);

		async move { Err::<u32, TestError>(TestError::Permanent) }
	})
	.await;

	assert_eq!(attempted.outcome, Outcome::failed("permanent", 1));

	assert_eq!(attempted.attempts(), 1);

	assert_eq!(attempted.retried(), 0);

	assert_eq!(attempted.last_error, Some(TestError::Permanent));

	assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn Run_With_Uses_Explicit_Classifier() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run_with(
		RetryPolicy::new(4),
		|error: &&'static str| *error == "retry",
		|attempt| {
			calls.fetch_add(1, Ordering::SeqCst);

			async move { if attempt < 3 { Err("retry") } else { Ok(11u32) } }
		},
	)
	.await;

	assert_eq!(attempted.outcome, Outcome::delivered(11));

	assert_eq!(attempted.attempts(), 3);

	assert_eq!(calls.load(Ordering::SeqCst), 3);

	let stopped = Attempt::run_with(
		RetryPolicy::new(4),
		|_error: &&'static str| false,
		|_attempt| async move { Err::<u32, &'static str>("permanent") },
	)
	.await;

	assert_eq!(stopped.outcome, Outcome::failed("permanent", 1));

	assert_eq!(stopped.attempts(), 1);
}

#[tokio::test]
async fn Zero_Attempt_Policy_Is_Clamped_To_One() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(RetryPolicy::new(0), |_attempt| {
		calls.fetch_add(1, Ordering::SeqCst);

		async move { Err::<u32, TestError>(TestError::Transient) }
	})
	.await;

	assert_eq!(attempted.outcome, Outcome::failed("transient", 1));

	assert_eq!(attempted.attempts(), 1);

	assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn Skip_Predicate_Decides_Delivered_Or_Skipped() {
	assert_eq!(
		Skip::guard(true, 5u32, "disabled"),
		Outcome::Delivered { value: 5 }
	);

	assert_eq!(
		Skip::guard(false, 5u32, "disabled"),
		Outcome::Skipped { reason: "disabled".into() }
	);

	assert_eq!(
		Skip::filter(vec![1u32, 2], |value| value.len() == 2, "wrong shape"),
		Outcome::Delivered { value: vec![1u32, 2] }
	);

	assert_eq!(
		Skip::filter(vec![1u32, 2], |value| value.len() == 3, "wrong shape"),
		Outcome::Skipped { reason: "wrong shape".into() }
	);
}

#[test]
fn Outcome_Helpers_Classify_Values_Details_And_Loss() {
	assert_eq!(Outcome::delivered(1u32).kind(), OutcomeKind::Delivered);

	assert_eq!(Outcome::queued(1u32).kind(), OutcomeKind::Queued);

	assert_eq!(
		Outcome::degraded(1u32, "fallback").kind(),
		OutcomeKind::Degraded
	);

	assert_eq!(Outcome::<u32>::skipped("off").kind(), OutcomeKind::Skipped);

	assert_eq!(Outcome::<u32>::dropped("full").kind(), OutcomeKind::Dropped);

	assert_eq!(Outcome::<u32>::failed("boom", 2).kind(), OutcomeKind::Failed);

	for kind in OutcomeKind::ALL.iter().copied() {
		assert_eq!(OutcomeKind::ALL[kind.index()], kind);
	}

	assert_eq!(OutcomeKind::Delivered.as_str(), "delivered");

	assert_eq!(OutcomeKind::Failed.as_str(), "failed");

	assert_eq!(OutcomeKind::Queued.to_string(), "queued");

	assert!(Outcome::delivered(1u32).is_ok());

	assert!(Outcome::queued(1u32).is_ok());

	assert!(Outcome::degraded(1u32, "fallback").is_ok());

	assert!(Outcome::<u32>::skipped("off").is_ok());

	assert!(!Outcome::<u32>::dropped("full").is_ok());

	assert!(!Outcome::<u32>::failed("boom", 2).is_ok());

	assert_eq!(Outcome::delivered(1u32).value(), Some(&1));

	assert_eq!(Outcome::queued(2u32).value(), Some(&2));

	assert_eq!(Outcome::degraded(3u32, "fallback").value(), Some(&3));

	assert_eq!(Outcome::<u32>::skipped("off").value(), None);

	assert_eq!(Outcome::<u32>::dropped("full").into_value(), None);

	assert_eq!(Outcome::delivered(4u32).into_value(), Some(4));

	assert_eq!(Outcome::delivered(4u32).detail(), None);

	assert_eq!(Outcome::degraded(4u32, "fallback").detail(), Some("fallback"));

	assert_eq!(Outcome::<u32>::skipped("off").detail(), Some("off"));

	assert_eq!(Outcome::<u32>::dropped("full").detail(), Some("full"));

	assert_eq!(Outcome::<u32>::failed("boom", 2).detail(), Some("boom"));

	assert_eq!(Outcome::<u32>::failed("boom", 2).failed_attempts(), Some(2));

	assert_eq!(Outcome::delivered(1u32).failed_attempts(), None);

	assert!(Outcome::delivered(1u32).is_delivered());

	assert!(!Outcome::queued(1u32).is_delivered());

	assert!(Outcome::<u32>::failed("boom", 2).is_failed());
}

#[tokio::test]
async fn Metrics_Count_Outcomes_And_Attempts() {
	let mut metrics = Metrics::new();

	assert!(metrics.is_empty());

	metrics.record(&Outcome::delivered(1u32));

	metrics.record(&Outcome::queued(2u32));

	metrics.record(&Outcome::degraded(3u32, "fallback"));

	metrics.record(&Outcome::<u32>::skipped("off"));

	metrics.record(&Outcome::<u32>::dropped("full"));

	metrics.record(&Outcome::<u32>::failed("boom", 2));

	metrics.record_attempts(4);

	assert_eq!(metrics.delivered.Value(), 1);

	assert_eq!(metrics.queued.Value(), 1);

	assert_eq!(metrics.degraded.Value(), 1);

	assert_eq!(metrics.skipped.Value(), 1);

	assert_eq!(metrics.dropped.Value(), 1);

	assert_eq!(metrics.failed.Value(), 1);

	assert_eq!(metrics.attempts.Value(), 4);

	assert_eq!(metrics.total().Value(), 6);

	assert!(!metrics.is_empty());

	let attempted = Attempt::run(RetryPolicy::new(2), |_attempt| {
		async { Err::<u32, TestError>(TestError::Transient) }
	})
	.await;

	let mut retry_metrics = Metrics::new();

	retry_metrics.record_attempted(&attempted);

	assert_eq!(retry_metrics.attempts.Value(), 2);

	assert_eq!(retry_metrics.failed.Value(), 1);

	assert_eq!(retry_metrics.total().Value(), 1);

	let mut saturated = Metrics::new();

	saturated.failed = Carrier::ContainerCount::New(u64::MAX);

	saturated.record(&Outcome::<u32>::failed("boom", 1));

	assert_eq!(saturated.failed.Value(), u64::MAX);

	saturated.attempts = Carrier::ContainerCount::New(u64::MAX);

	saturated.record_attempts(3);

	assert_eq!(saturated.attempts.Value(), u64::MAX);

	let (outcome, attempts, last_error) = attempted.into_parts();

	assert_eq!(outcome, Outcome::failed("transient", 2));

	assert_eq!(attempts, 2);

	assert_eq!(last_error, Some(TestError::Transient));
}

#[tokio::test]
async fn Exponential_Policy_Retries_Then_Succeeds_And_Stays_Bounded() {
	let calls = AtomicU32::new(0);

	let attempted = Attempt::run(
		RetryPolicy::with_exponential_backoff(
			3,
			Duration::from_millis(1),
			Duration::from_millis(2),
		),
		|attempt| {
			calls.fetch_add(1, Ordering::SeqCst);

			async move {
				if attempt < 3 { Err(TestError::Transient) } else { Ok(13u32) }
			}
		},
	)
	.await;

	assert_eq!(attempted.outcome, Outcome::delivered(13));

	assert_eq!(attempted.attempts(), 3);

	assert_eq!(attempted.retried(), 2);

	assert_eq!(calls.load(Ordering::SeqCst), 3);

	// Exhausting the attempt bound stops at the bound even with a maximum
	// delay configured.
	let exhausted_calls = AtomicU32::new(0);

	let exhausted = Attempt::run(
		RetryPolicy::with_exponential_backoff(
			3,
			Duration::from_millis(1),
			Duration::from_millis(2),
		),
		|_attempt| {
			exhausted_calls.fetch_add(1, Ordering::SeqCst);

			async { Err::<u32, TestError>(TestError::Transient) }
		},
	)
	.await;

	assert_eq!(exhausted.outcome, Outcome::failed("transient", 3));

	assert_eq!(exhausted.attempts(), 3);

	assert_eq!(exhausted.retried(), 2);

	assert_eq!(exhausted_calls.load(Ordering::SeqCst), 3);

	// A non-retryable error still stops after one attempt.
	let permanent_calls = AtomicU32::new(0);

	let permanent = Attempt::run(
		RetryPolicy::with_exponential_backoff(
			5,
			Duration::from_millis(1),
			Duration::from_millis(2),
		),
		|_attempt| {
			permanent_calls.fetch_add(1, Ordering::SeqCst);

			async { Err::<u32, TestError>(TestError::Permanent) }
		},
	)
	.await;

	assert_eq!(permanent.outcome, Outcome::failed("permanent", 1));

	assert_eq!(permanent.attempts(), 1);

	assert_eq!(permanent.retried(), 0);

	assert_eq!(permanent_calls.load(Ordering::SeqCst), 1);
}
