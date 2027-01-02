//! # Reactor::Test::Round::Operation_Stress_And_Edge_Cases: panic, timeout and race hardening
//!
//! ## Contract
//!
//! - A panicking attempt future or factory MUST settle as `Cancelled` without
//!   leaking its slot, permit or caller reply, in unwinding builds.
//! - A zero timeout MUST never poll the future; cancellation already signalled
//!   before the zero timeout MUST win as `Cancelled`.
//! - A huge retry backoff (fixed or exponential) MUST be interruptible by
//!   cancellation and reclaim the in-flight permit.
//! - Concurrent submits MUST respect the permit bound and settle once; racing
//!   `cancel` and `complete` on the same key MUST deliver exactly one
//!   settlement and one completion per key.
//! - Overload refusals MUST not start futures or leak permits; absurd in-flight
//!   bounds MUST be clamped instead of panicking.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime for stress cases and a fresh
//!   current-thread runtime for the deterministic pre-cancelled zero-timeout
//!   case. Panicking attempts intentionally print through the default panic
//!   hook; assertions observe outcomes, counters and cleanup only.

use std::{
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicU32, Ordering},
	},
	time::Duration,
};

use ::Hosted::Execution::BestEffort::RetryPolicy::RetryPolicy;
use ::Reactor::{
	Operation::{CompletionStatus, OperationError, Outcome, SubmitError},
	RequestKey,
};

use super::Operation_Support::{eventually, forward, next, runtime};

/// An operation future that panics with the right `Result` output type.
fn panicking_result() -> Result<u32, String> {
	panic!("operation future panicked")
}

#[test]
fn Panicking_Future_Is_Settled_And_Releases_Slot_And_Permit() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let handle =
			operations.submit(async { panicking_result() }).await.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		assert_eq!(operations.in_flight(), 0);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.completed.Value(), 0);

		assert_eq!(snapshot.failed.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		// The only permit is reclaimed: another operation is admitted.
		let after = tokio::time::timeout(
			Duration::from_secs(5),
			operations.submit(async { Ok::<u32, String>(9) }),
		)
		.await
		.expect("permit reclaimed after a panicking attempt")
		.unwrap();

		let after_key = after.key();

		assert_eq!(after.wait().await, Ok(9));

		assert_eq!(next(&mut events).await, (after_key, Outcome::Completed(9)));

		assert_eq!(operations.metrics().active.Value(), 0);

		assert_eq!(operations.in_flight(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Panicking_Factory_Is_Settled_Without_Leaking_A_Slot() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let handle = operations
			.submit_with(
				|_attempt: u32| -> std::future::Ready<Result<u32, String>> {
					panic!("operation factory panicked")
				},
				RetryPolicy::none(),
				None,
			)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		assert_eq!(operations.in_flight(), 0);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.retries.Value(), 0);

		let after = tokio::time::timeout(
			Duration::from_secs(5),
			operations.submit(async { Ok::<u32, String>(4) }),
		)
		.await
		.expect("permit reclaimed after a panicking factory")
		.unwrap();

		let after_key = after.key();

		assert_eq!(after.wait().await, Ok(4));

		assert_eq!(next(&mut events).await, (after_key, Outcome::Completed(4)));

		assert_eq!(operations.metrics().active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Zero_Timeout_Never_Polls_Future() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let polled = Arc::new(AtomicBool::new(false));

		let flag = polled.clone();

		let handle = operations
			.try_submit_timeout(
				async move {
					flag.store(true, Ordering::SeqCst);

					Ok::<u32, String>(1)
				},
				Duration::ZERO,
			)
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Err(OperationError::TimedOut));

		assert_eq!(next(&mut events).await, (key, Outcome::TimedOut));

		assert!(!polled.load(Ordering::SeqCst));

		assert_eq!(operations.metrics().timed_out.Value(), 1);

		assert_eq!(operations.metrics().cancelled.Value(), 0);

		assert_eq!(operations.metrics().active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Cancellation_Signalled_Before_Zero_Timeout_Settles_Cancelled() {
	let runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("current-thread runtime builds");

	runtime.block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let polled = Arc::new(AtomicBool::new(false));

		let flag = polled.clone();

		let handle = operations
			.try_submit_timeout(
				async move {
					flag.store(true, Ordering::SeqCst);

					Ok::<u32, String>(1)
				},
				Duration::ZERO,
			)
			.unwrap();

		let key = handle.key();

		// On this current-thread runtime no spawned task has been polled yet,
		// so dropping the armed handle signals cancellation first.
		drop(handle);

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		assert!(!polled.load(Ordering::SeqCst));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.timed_out.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(operations.in_flight(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Huge_Backoff_Is_Interruptible_By_Cancellation() {
	for Policy in [
		RetryPolicy::with_backoff(16, Duration::MAX),
		RetryPolicy::with_exponential_backoff(16, Duration::MAX, Duration::MAX),
	] {
		runtime().block_on(async {
			let (operations, mut events, task) = forward::<u32, String>(16, 1);

			let attempts = Arc::new(AtomicU32::new(0));

			let counter = attempts.clone();

			let handle = operations
				.submit_with(
					move |_attempt| {
						let counter = counter.clone();

						async move {
							counter.fetch_add(1, Ordering::Relaxed);

							Err::<u32, String>("retry me".to_owned())
						}
					},
					Policy,
					None,
				)
				.await
				.unwrap();

			let key = handle.key();

			eventually(|| operations.metrics().retries.Value() == 1).await;

			assert_eq!(attempts.load(Ordering::Relaxed), 1);

			assert!(operations.cancel(key).await);

			assert_eq!(handle.wait().await, Err(OperationError::Cancelled));

			assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

			assert_eq!(attempts.load(Ordering::Relaxed), 1);

			eventually(|| operations.in_flight() == 0).await;

			let snapshot = operations.metrics();

			assert_eq!(snapshot.timed_out.Value(), 0);

			assert_eq!(snapshot.failed.Value(), 0);

			assert_eq!(snapshot.active.Value(), 0);

			assert_eq!(snapshot.stale_completions.Value(), 0);

			let after = tokio::time::timeout(
				Duration::from_secs(5),
				operations.submit(async { Ok::<u32, String>(3) }),
			)
			.await
			.expect("permit reclaimed after cancelling a huge backoff")
			.unwrap();

			let after_key = after.key();

			assert_eq!(after.wait().await, Ok(3));

			assert_eq!(
				next(&mut events).await,
				(after_key, Outcome::Completed(3))
			);

			drop(operations);

			task.await.unwrap();
		});
	}
}

#[test]
fn Concurrent_Submits_Respect_Permit_Bound_And_Settle_Once() {
	runtime().block_on(async {
		const TOTAL: u32 = 160;

		let (operations, mut events, task) = forward::<u32, String>(256, 8);

		let mut workers = Vec::new();

		for index in 0..TOTAL {
			let operations = operations.clone();

			workers.push(tokio::spawn(async move {
				let handle = operations
					.submit(async move { Ok::<u32, String>(index) })
					.await
					.unwrap();

				let key = handle.key();

				(key, handle.wait().await.expect("operation succeeds"))
			}));
		}

		let mut results: Vec<(RequestKey, u32)> = Vec::new();

		for worker in workers {
			results.push(
				tokio::time::timeout(Duration::from_secs(20), worker)
					.await
					.expect("submit worker completes")
					.unwrap(),
			);
		}

		assert_eq!(results.len(), TOTAL as usize);

		let mut values: Vec<u32> =
			results.iter().map(|(_key, value)| *value).collect();

		values.sort_unstable();

		assert_eq!(values, (0..TOTAL).collect::<Vec<_>>());

		let mut keys: Vec<String> =
			results.iter().map(|(key, _value)| format!("{key:?}")).collect();

		keys.sort();

		keys.dedup();

		assert_eq!(keys.len(), TOTAL as usize);

		let mut delivered_keys: Vec<RequestKey> = Vec::new();

		for _ in 0..TOTAL {
			let (key, outcome) = next(&mut events).await;

			assert!(matches!(outcome, Outcome::Completed(_)));

			delivered_keys.push(key);
		}

		assert!(events.try_recv().is_err());

		delivered_keys.sort_by_key(|key| format!("{key:?}"));

		delivered_keys.dedup();

		assert_eq!(delivered_keys.len(), TOTAL as usize);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), u64::from(TOTAL));

		assert_eq!(snapshot.completed.Value(), u64::from(TOTAL));

		assert_eq!(snapshot.failed.Value(), 0);

		assert_eq!(snapshot.cancelled.Value(), 0);

		assert_eq!(snapshot.timed_out.Value(), 0);

		assert_eq!(snapshot.rejected.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(operations.in_flight(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Racing_Cancel_And_Complete_Settle_Each_Operation_Exactly_Once() {
	runtime().block_on(async {
		const TOTAL: u32 = 48;

		let (operations, mut events, task) =
			forward::<u32, String>(256, TOTAL as usize);

		let mut handles = Vec::new();

		let mut races = Vec::new();

		for index in 0..TOTAL {
			let handle = operations
				.try_submit(std::future::pending::<Result<u32, String>>())
				.unwrap();

			let key = handle.key();

			handles.push((handle, index));

			let canceler = {
				let operations = operations.clone();

				tokio::spawn(async move { operations.cancel(key).await })
			};

			let completer = {
				let operations = operations.clone();

				tokio::spawn(async move {
					operations.complete(key, Outcome::Completed(index)).await
				})
			};

			races.push((key, index, canceler, completer));
		}

		let mut expected: Vec<(RequestKey, Outcome<u32, String>)> = Vec::new();

		let mut expected_by_index: Vec<Option<Outcome<u32, String>>> =
			vec![None; TOTAL as usize];

		let mut cancelled_wins = 0u64;

		for (key, index, canceler, completer) in races {
			let cancelled =
				tokio::time::timeout(Duration::from_secs(10), canceler)
					.await
					.expect("cancel racer completes")
					.unwrap();

			let delivered = matches!(
				tokio::time::timeout(Duration::from_secs(10), completer)
					.await
					.expect("complete racer completes")
					.unwrap(),
				CompletionStatus::Delivered
			);

			assert!(
				cancelled ^ delivered,
				"exactly one of cancel/complete wins for {key:?}"
			);

			let outcome = if cancelled {
				cancelled_wins += 1;

				Outcome::Cancelled
			} else {
				Outcome::Completed(index)
			};

			expected_by_index[index as usize] = Some(outcome.clone());

			expected.push((key, outcome));
		}

		for (handle, index) in handles {
			match expected_by_index[index as usize].as_ref() {
				Some(Outcome::Cancelled) => {
					assert_eq!(
						handle.wait().await,
						Err(OperationError::Cancelled)
					);
				},

				Some(Outcome::Completed(value)) => {
					assert_eq!(handle.wait().await, Ok(*value));
				},

				other => panic!("unexpected expected outcome {other:?}"),
			}
		}

		let mut delivered: Vec<(RequestKey, Outcome<u32, String>)> = Vec::new();

		for _ in 0..TOTAL {
			delivered.push(next(&mut events).await);
		}

		assert!(events.try_recv().is_err());

		expected.sort_by_key(|(key, _outcome)| format!("{key:?}"));

		delivered.sort_by_key(|(key, _outcome)| format!("{key:?}"));

		assert_eq!(delivered, expected);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), u64::from(TOTAL));

		assert_eq!(
			snapshot.completed.Value() + snapshot.cancelled.Value(),
			u64::from(TOTAL)
		);

		assert_eq!(snapshot.failed.Value(), 0);

		assert_eq!(snapshot.degraded.Value(), 0);

		assert_eq!(snapshot.timed_out.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), cancelled_wins);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(operations.in_flight(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Overload_Refusals_Do_Not_Start_Futures_Or_Leak_Permits() {
	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 1);

		let started = Arc::new(AtomicBool::new(false));

		let hold = operations
			.try_submit(std::future::pending::<Result<u32, String>>())
			.unwrap();

		let hold_key = hold.key();

		for _ in 0..64 {
			let flag = started.clone();

			match operations.try_submit(async move {
				flag.store(true, Ordering::SeqCst);

				Ok::<u32, String>(1)
			}) {
				Err(SubmitError::Overloaded(future)) => {
					drop(future);
				},

				_ => panic!("expected an overload refusal"),
			}
		}

		assert!(!started.load(Ordering::SeqCst));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.rejected.Value(), 64);

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.active.Value(), 1);

		assert_eq!(operations.in_flight(), 1);

		assert!(operations.cancel(hold_key).await);

		assert_eq!(hold.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (hold_key, Outcome::Cancelled));

		eventually(|| operations.in_flight() == 0).await;

		let after = tokio::time::timeout(
			Duration::from_secs(5),
			operations.submit(async { Ok::<u32, String>(2) }),
		)
		.await
		.expect("the single permit is reclaimed")
		.unwrap();

		let after_key = after.key();

		assert_eq!(after.wait().await, Ok(2));

		assert_eq!(next(&mut events).await, (after_key, Outcome::Completed(2)));

		let final_snapshot = operations.metrics();

		assert_eq!(final_snapshot.rejected.Value(), 64);

		assert_eq!(final_snapshot.submitted.Value(), 2);

		assert_eq!(final_snapshot.active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Absurd_In_Flight_Bound_Is_Clamped_Not_A_Panic() {
	runtime().block_on(async {
		let (operations, _events, task) =
			forward::<u32, String>(16, usize::MAX);

		assert_eq!(
			operations.max_in_flight(),
			tokio::sync::Semaphore::MAX_PERMITS
		);

		assert_eq!(
			operations
				.try_submit(async { Ok::<u32, String>(1) })
				.unwrap()
				.wait()
				.await,
			Ok(1)
		);

		drop(operations);

		task.await.unwrap();
	});
}
