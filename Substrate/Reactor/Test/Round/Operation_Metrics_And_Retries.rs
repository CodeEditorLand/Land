//! # Reactor::Test::Round::Operation_Metrics_And_Retries: counters, retry and best-effort hook
//!
//! ## Contract
//!
//! - `MetricsSnapshot` MUST count every admitted, active, completed, failed,
//!   degraded, timed-out, cancelled, rejected, stale and retried event.
//! - `submit_with` MUST call the factory with 1-based attempt numbers, retry
//!   failed attempts up to the policy bound, sleep its backoff, and count each
//!   retry.
//! - A best-effort policy MUST settle exhausted retries as `Degraded(error)`
//!   and a hard policy as `Failed(error)`.
//! - `AttemptPolicy` MUST let a caller-owned policy classify errors: a
//!   non-retryable error MUST fail after one attempt with no retry.
//! - `RetryPolicy` MUST clamp attempts to `1..=16` and default to `none()`.
//! - `RetryPolicy::with_exponential_backoff` MUST clamp attempts to `1..=16`,
//!   grow the delay from the base up to the maximum delay through
//!   `Hosted::Backoff::Exponential`, and remain deterministic (no jitter).
//! - `AttemptPolicy::backoff_for_attempt` MUST default to the fixed `backoff`
//!   delay, and `RetryPolicy` MUST forward its per-attempt schedule through it.
//! - The shared `Hosted::Execution::BestEffort::RetryPolicy` MUST plug into the
//!   operation runtime through its `AttemptPolicy` implementation, and a
//!   caller adapter MUST be able to classify errors and set `best_effort`.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime and millisecond backoffs; exponential
//!   delays are asserted through the policy schedule and observable retry
//!   counts rather than wall-clock timing.

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
};

use ::Hosted::Execution::BestEffort::{
	RetryPolicy,
	Retryable,
};
use ::Reactor::Operation::{
	AttemptPolicy,
	OperationError,
	Outcome,
};

use super::Operation_Support::{forward, next, runtime};

#[test]
fn Counts_Every_Outcome_Kind() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(32, 4);

		let completed =
			operations.submit(async { Ok::<u32, String>(1) }).await.unwrap();

		assert_eq!(completed.wait().await, Ok(1));

		let failed = operations
			.submit(async { Err::<u32, String>("bad".to_owned()) })
			.await
			.unwrap();

		assert_eq!(
			failed.wait().await,
			Err(OperationError::Failed("bad".to_owned()))
		);

		let cancelled = operations
			.submit(std::future::pending::<Result<u32, String>>())
			.await
			.unwrap();

		assert!(operations.cancel(cancelled.key()).await);

		assert_eq!(cancelled.wait().await, Err(OperationError::Cancelled));

		let timed_out = operations
			.submit_timeout(
				std::future::pending::<Result<u32, String>>(),
				Duration::from_millis(20),
			)
			.await
			.unwrap();

		assert_eq!(timed_out.wait().await, Err(OperationError::TimedOut));

		let degraded = operations
			.submit_with(
				|_attempt| async { Err::<u32, String>("soft".to_owned()) },
				RetryPolicy::new(2).best_effort(),
				None,
			)
			.await
			.unwrap();

		assert_eq!(
			degraded.wait().await,
			Err(OperationError::Degraded("soft".to_owned()))
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 5);

		assert_eq!(snapshot.active, 0);

		assert_eq!(snapshot.completed, 1);

		assert_eq!(snapshot.failed, 1);

		assert_eq!(snapshot.degraded, 1);

		assert_eq!(snapshot.timed_out, 1);

		assert_eq!(snapshot.cancelled, 1);

		assert_eq!(snapshot.rejected, 0);

		assert_eq!(snapshot.stale_completions, 0);

		assert_eq!(snapshot.retries, 1);

		let mut outcomes = Vec::new();

		for _ in 0..5 {
			outcomes.push(next(&mut events).await.1);
		}

		assert!(outcomes.contains(&Outcome::Completed(1)));

		assert!(outcomes.contains(&Outcome::Failed("bad".to_owned())));

		assert!(outcomes.contains(&Outcome::Degraded("soft".to_owned())));

		assert!(outcomes.contains(&Outcome::Cancelled));

		assert!(outcomes.contains(&Outcome::TimedOut));

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Retries_Until_Success_And_Counts_Attempts() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let attempts = Arc::new(AtomicU32::new(0));

		let counter = attempts.clone();

		let handle = operations
			.submit_with(
				move |attempt| {
					let counter = counter.clone();

					async move {
						counter.fetch_add(1, Ordering::Relaxed);

						if attempt < 3 {
							Err::<u32, String>(format!("fail-{attempt}"))
						} else {
							Ok(7)
						}
					}
				},
				RetryPolicy::with_backoff(4, Duration::from_millis(2)),
				None,
			)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Ok(7));

		assert_eq!(attempts.load(Ordering::Relaxed), 3);

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(7)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 1);

		assert_eq!(snapshot.completed, 1);

		assert_eq!(snapshot.failed, 0);

		assert_eq!(snapshot.degraded, 0);

		assert_eq!(snapshot.retries, 2);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Best_Effort_Exhaustion_Is_Degraded_And_Hard_Exhaustion_Is_Failed() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let soft = operations
			.submit_with(
				|attempt| {
					async move { Err::<u32, String>(format!("soft-{attempt}")) }
				},
				RetryPolicy::new(3).best_effort(),
				None,
			)
			.await
			.unwrap();

		let soft_key = soft.key();

		assert_eq!(
			soft.wait().await,
			Err(OperationError::Degraded("soft-3".to_owned()))
		);

		assert_eq!(
			next(&mut events).await,
			(soft_key, Outcome::Degraded("soft-3".to_owned()))
		);

		let hard = operations
			.submit_with(
				|attempt| {
					async move { Err::<u32, String>(format!("hard-{attempt}")) }
				},
				RetryPolicy::new(2),
				None,
			)
			.await
			.unwrap();

		let hard_key = hard.key();

		assert_eq!(
			hard.wait().await,
			Err(OperationError::Failed("hard-2".to_owned()))
		);

		assert_eq!(
			next(&mut events).await,
			(hard_key, Outcome::Failed("hard-2".to_owned()))
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.degraded, 1);

		assert_eq!(snapshot.failed, 1);

		assert_eq!(snapshot.retries, 3);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Retry_Policy_Clamps_And_Caller_Policy_Classifies_Errors() {
	runtime().block_on(async {
		assert_eq!(RetryPolicy::new(0).max_attempts(), 1);

		assert_eq!(RetryPolicy::new(1_000).max_attempts(), 16);

		assert_eq!(RetryPolicy::none(), RetryPolicy::default());

		assert_eq!(RetryPolicy::none().max_attempts(), 1);

		assert!(!RetryPolicy::none().is_best_effort());

		assert!(RetryPolicy::new(2).best_effort().is_best_effort());

		assert_eq!(
			RetryPolicy::with_backoff(2, Duration::from_millis(5)).backoff(),
			Duration::from_millis(5)
		);

		struct TransientOnly;

		impl AttemptPolicy<String> for TransientOnly {
			fn max_attempts(&self) -> u32 { 3 }

			fn should_retry(&self, error:&String) -> bool {
				error == "transient"
			}
		}

		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let permanent = operations
			.submit_with(
				|_attempt| async { Err::<u32, String>("permanent".to_owned()) },
				TransientOnly,
				None,
			)
			.await
			.unwrap();

		let permanent_key = permanent.key();

		assert_eq!(
			permanent.wait().await,
			Err(OperationError::Failed("permanent".to_owned()))
		);

		assert_eq!(
			next(&mut events).await,
			(permanent_key, Outcome::Failed("permanent".to_owned()))
		);

		assert_eq!(operations.metrics().retries, 0);

		let transient = operations
			.submit_with(
				|_attempt| async { Err::<u32, String>("transient".to_owned()) },
				TransientOnly,
				None,
			)
			.await
			.unwrap();

		let transient_key = transient.key();

		assert_eq!(
			transient.wait().await,
			Err(OperationError::Failed("transient".to_owned()))
		);

		assert_eq!(
			next(&mut events).await,
			(transient_key, Outcome::Failed("transient".to_owned()))
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.retries, 2);

		assert_eq!(snapshot.failed, 2);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}

/// Adapter that plugs `Hosted::Execution::BestEffort::Retryable` error
/// classification into the operation runtime while delegating the shared
/// policy's bound, backoff and best-effort flag.
struct IOBestEffort(RetryPolicy);

impl AttemptPolicy<Arc<std::io::Error>> for IOBestEffort {
	fn max_attempts(&self) -> u32 { self.0.max_attempts() }

	fn backoff(&self) -> Duration { self.0.backoff() }

	fn backoff_for_attempt(&self, attempt:u32) -> Duration {
		self.0.backoff_for_attempt(attempt)
	}

	fn should_retry(&self, error:&Arc<std::io::Error>) -> bool {
		error.is_retryable()
	}

	fn is_best_effort(&self) -> bool { self.0.is_best_effort() }
}

#[test]
fn BestEffort_Adapter_Plugs_Into_AttemptPolicy() {
	runtime().block_on(async {
		let Exponential =
			IOBestEffort(RetryPolicy::with_exponential_backoff(
				4,
				Duration::from_millis(5),
				Duration::from_millis(15),
			));

		assert_eq!(
			<IOBestEffort as AttemptPolicy<Arc<std::io::Error>>>::backoff_for_attempt(
				&Exponential,

				2,
			),

			Duration::from_millis(10)
		);

		assert_eq!(
			<IOBestEffort as AttemptPolicy<Arc<std::io::Error>>>::backoff_for_attempt(
				&Exponential,

				3,
			),

			Duration::from_millis(15)
		);

		let (operations, mut events, task) =
			forward::<u32, Arc<std::io::Error>>(16, 2);

		let attempts = Arc::new(AtomicU32::new(0));

		let counter = attempts.clone();

		let policy = IOBestEffort(
			RetryPolicy::with_backoff(3, Duration::from_millis(1))
				.best_effort(),
		);

		let handle = operations
			.submit_with(
				move |_attempt| {
					let counter = counter.clone();

					async move {
						counter.fetch_add(1, Ordering::Relaxed);

						Err::<u32, Arc<std::io::Error>>(Arc::new(
							std::io::Error::new(
								std::io::ErrorKind::ConnectionReset,
								"reset",
							),
						))
					}
				},
				policy,
				None,
			)
			.await
			.unwrap();

		let key = handle.key();

		match handle.wait().await {
			Err(OperationError::Degraded(error)) => {
				assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset);
			},

			other => panic!("expected a degraded io error, got {other:?}"),
		}

		assert_eq!(attempts.load(Ordering::Relaxed), 3);

		let (event_key, outcome) = next(&mut events).await;

		assert_eq!(event_key, key);

		assert!(matches!(outcome, Outcome::Degraded(_)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.degraded, 1);

		assert_eq!(snapshot.retries, 2);

		assert_eq!(snapshot.failed, 0);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Exponential_Backoff_Is_Clamped_Capped_And_Deterministic() {
	let Base = Duration::from_millis(10);

	let Maximum = Duration::from_millis(35);

	let Policy = RetryPolicy::with_exponential_backoff(100, Base, Maximum);

	// Attempt budget and base/maximum accessors keep the existing clamping.
	assert_eq!(Policy.max_attempts(), 16);

	assert_eq!(Policy.backoff(), Base);

	assert_eq!(Policy.max_backoff(), Maximum);

	assert!(!Policy.is_best_effort());

	assert!(Policy.best_effort().is_best_effort());

	assert_eq!(
		RetryPolicy::with_exponential_backoff(0, Base, Maximum).max_attempts(),
		1
	);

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

	// Total edge cases delegated to Hosted::Backoff::Exponential: zero
	// base or maximum sleeps zero; a base at or above the maximum sleeps the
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

	// A fixed policy keeps its fixed delay for every attempt.
	let Fixed = RetryPolicy::with_backoff(4, Base);

	assert_eq!(Fixed.backoff_for_attempt(1), Base);

	assert_eq!(Fixed.backoff_for_attempt(7), Base);

	assert_eq!(Fixed.max_backoff(), Base);

	// The AttemptPolicy implementation forwards the per-attempt schedule; a
	// custom policy that only defines `backoff` keeps the defaulted fixed
	// delay.
	assert_eq!(
		<RetryPolicy as AttemptPolicy<String>>::backoff_for_attempt(&Policy, 3),
		Maximum
	);

	assert_eq!(
		<RetryPolicy as AttemptPolicy<String>>::backoff_for_attempt(&Fixed, 3),
		Base
	);

	struct FixedOnly;

	impl AttemptPolicy<String> for FixedOnly {
		fn max_attempts(&self) -> u32 { 4 }

		fn backoff(&self) -> Duration { Duration::from_millis(7) }

		fn should_retry(&self, _error:&String) -> bool { true }
	}

	assert_eq!(
		<FixedOnly as AttemptPolicy<String>>::backoff_for_attempt(
			&FixedOnly, 1
		),
		Duration::from_millis(7)
	);

	assert_eq!(
		<FixedOnly as AttemptPolicy<String>>::backoff_for_attempt(
			&FixedOnly, 4
		),
		Duration::from_millis(7)
	);
}

#[test]
fn Exponential_Retry_Succeeds_And_Bounds_Exhaustion() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let attempts = Arc::new(AtomicU32::new(0));

		let counter = attempts.clone();

		let handle = operations
			.submit_with(
				move |attempt| {
					let counter = counter.clone();

					async move {
						counter.fetch_add(1, Ordering::Relaxed);

						if attempt < 3 {
							Err::<u32, String>(format!("fail-{attempt}"))
						} else {
							Ok(11)
						}
					}
				},
				RetryPolicy::with_exponential_backoff(
					4,
					Duration::from_millis(1),
					Duration::from_millis(3),
				)
				.best_effort(),
				None,
			)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Ok(11));

		assert_eq!(attempts.load(Ordering::Relaxed), 3);

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(11)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 1);

		assert_eq!(snapshot.completed, 1);

		assert_eq!(snapshot.retries, 2);

		assert_eq!(snapshot.failed, 0);

		assert_eq!(snapshot.degraded, 0);

		assert_eq!(snapshot.active, 0);

		// Exhaustion stops at the clamped attempt bound and settles as
		// Degraded for a best-effort policy.
		let exhausted = operations
			.submit_with(
				|attempt| {
					async move { Err::<u32, String>(format!("soft-{attempt}")) }
				},
				RetryPolicy::with_exponential_backoff(
					3,
					Duration::from_millis(1),
					Duration::from_millis(2),
				)
				.best_effort(),
				None,
			)
			.await
			.unwrap();

		let exhausted_key = exhausted.key();

		assert_eq!(
			exhausted.wait().await,
			Err(OperationError::Degraded("soft-3".to_owned()))
		);

		assert_eq!(
			next(&mut events).await,
			(exhausted_key, Outcome::Degraded("soft-3".to_owned()))
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 2);

		assert_eq!(snapshot.degraded, 1);

		assert_eq!(snapshot.retries, 4);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}
