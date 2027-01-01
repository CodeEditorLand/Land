//! # Reactor::Test::Round::Operation_Cancels_And_Times_Out: cancellation, timeouts and cleanup
//!
//! ## Contract
//!
//! - `cancel(key)` MUST settle a pending operation as `Cancelled`, reply
//!   `OperationError::Cancelled`, route one `Cancelled` completion and return
//!   `true`; a second cancel or a cancel after completion MUST return `false`
//!   without a reply or a second completion.
//! - A cancelled or timed-out task MUST drop its future and release its
//!   in-flight permit.
//! - A per-operation timeout MUST settle `TimedOut` (including during retry
//!   backoff) and a zero timeout MUST settle immediately.
//! - `cancel_all()` MUST cancel exactly the operations live at the call and
//!   leave later admissions alone.
//! - Dropping an armed handle MUST cancel and clean up its slot and permit.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime and short real timeouts; assertions
//!   await completion events or observable cleanup instead of sleeping for a
//!   fixed cancellation delay.

use std::{
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering},
	},
	time::Duration,
};

use ::Hosted::Execution::BestEffort::RetryPolicy;

use ::Reactor::Operation::{OperationError, Outcome};

use tokio::sync::oneshot;

use super::Operation_Support::{eventually, forward, next, runtime};

#[test]
fn Cancels_Pending_Operation_And_Replies_Once() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 4);

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) =
			oneshot::channel::<Result<u32, String>>();

		let handle = operations
			.submit(async move {
				let _ = started_tx.send(());

				match release_rx.await {
					Ok(result) => result,

					Err(_) => Ok(0),
				}
			})
			.await
			.unwrap();

		let key = handle.key();

		started_rx.await.unwrap();

		assert_eq!(operations.in_flight(), 1);

		assert!(operations.cancel(key).await);

		assert_eq!(handle.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		eventually(|| release_tx.is_closed()).await;

		assert!(release_tx.send(Ok(5)).is_err());

		assert!(!operations.cancel(key).await);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.completed.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		assert!(events.try_recv().is_err());

		drop(operations);

		task.await.unwrap();

		assert!(events.recv().await.is_none());
	});
}

#[test]
fn Cancel_After_Completion_Is_Stale() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 4);

		let handle =
			operations.submit(async { Ok::<u32, String>(5) }).await.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Ok(5));

		assert!(!operations.cancel(key).await);

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(5)));

		assert!(events.try_recv().is_err());

		let snapshot = operations.metrics();

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Times_Out_Pending_Operation() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 4);

		let handle = operations
			.submit_timeout(
				std::future::pending::<Result<u32, String>>(),

				Duration::from_millis(20),
			)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Err(OperationError::TimedOut));

		assert_eq!(next(&mut events).await, (key, Outcome::TimedOut));

		assert!(!operations.cancel(key).await);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.timed_out.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 0);

		assert_eq!(snapshot.completed.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		// A zero timeout settles immediately without polling the future.
		let immediate = operations
			.submit_timeout(async { Ok::<u32, String>(1) }, Duration::ZERO)
			.await
			.unwrap();

		let immediate_key = immediate.key();

		assert_eq!(immediate.wait().await, Err(OperationError::TimedOut));

		assert_eq!(next(&mut events).await, (immediate_key, Outcome::TimedOut));

		assert_eq!(operations.metrics().timed_out.Value(), 2);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Timeout_Bounds_Retries_And_Backoff() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 4);

		let attempts = Arc::new(AtomicU32::new(0));

		let counter = attempts.clone();

		let handle = operations
			.submit_with(
				move |_attempt| {
					let counter = counter.clone();

					async move {
						counter.fetch_add(1, Ordering::Relaxed);

						Err::<u32, String>("again".to_owned())
					}
				},

				RetryPolicy::with_backoff(100, Duration::from_millis(50)),

				Some(Duration::from_millis(25)),
			)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Err(OperationError::TimedOut));

		assert_eq!(next(&mut events).await, (key, Outcome::TimedOut));

		assert_eq!(attempts.load(Ordering::Relaxed), 1);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.timed_out.Value(), 1);

		assert_eq!(snapshot.retries.Value(), 1);

		assert_eq!(snapshot.failed.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Cancel_All_Settles_Every_Live_Operation() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 8);

		let a = operations
			.submit(std::future::pending::<Result<u32, String>>())
			.await
			.unwrap();

		let b = operations
			.submit(std::future::pending::<Result<u32, String>>())
			.await
			.unwrap();

		let c = operations
			.try_submit(std::future::pending::<Result<u32, String>>())
			.unwrap();

		let mut expected = vec![a.key(), b.key(), c.key()];

		assert_eq!(operations.in_flight(), 3);

		assert_eq!(operations.cancel_all().await, 3);

		assert_eq!(operations.in_flight(), 0);

		assert_eq!(operations.cancel_all().await, 0);

		for handle in [a, b, c] {
			assert_eq!(handle.wait().await, Err(OperationError::Cancelled));
		}

		let mut delivered = Vec::new();

		for _ in 0..3 {
			let (key, outcome) = next(&mut events).await;

			assert_eq!(outcome, Outcome::Cancelled);

			delivered.push(key);
		}

		expected.sort_by_key(|key| format!("{key:?}"));

		delivered.sort_by_key(|key| format!("{key:?}"));

		assert_eq!(delivered, expected);

		// An operation admitted after `cancel_all` is unaffected.
		let after =
			operations.submit(async { Ok::<u32, String>(8) }).await.unwrap();

		let after_key = after.key();

		assert_eq!(after.wait().await, Ok(8));

		assert_eq!(next(&mut events).await, (after_key, Outcome::Completed(8)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.cancelled.Value(), 3);

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.submitted.Value(), 4);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Dropping_Handle_Cancels_And_Cleans_Up() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) =
			oneshot::channel::<Result<u32, String>>();

		let handle = operations
			.try_submit(async move {
				let _ = started_tx.send(());

				match release_rx.await {
					Ok(result) => result,

					Err(_) => Ok(0),
				}
			})
			.unwrap();

		started_rx.await.unwrap();

		let key = handle.key();

		drop(handle);

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		eventually(|| release_tx.is_closed()).await;

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		// The only permit is free again: a waiting submit is admitted.
		let after = tokio::time::timeout(
			Duration::from_secs(5),

			operations.submit(async { Ok::<u32, String>(6) }),
		)
		.await
		.expect("permit reclaimed after the dropped handle")
		.unwrap();

		let after_key = after.key();

		assert_eq!(after.wait().await, Ok(6));

		assert_eq!(next(&mut events).await, (after_key, Outcome::Completed(6)));

		assert_eq!(operations.metrics().active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Cancelled_Task_Drops_Future_And_Releases_Permit() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) =
			oneshot::channel::<Result<u32, String>>();

		let handle = operations
			.try_submit(async move {
				let _ = started_tx.send(());

				match release_rx.await {
					Ok(result) => result,

					Err(_) => Ok(0),
				}
			})
			.unwrap();

		started_rx.await.unwrap();

		let key = handle.key();

		let refused = operations.try_submit(async { Ok::<u32, String>(2) });

		assert!(matches!(
			refused,

			Err(::Reactor::Operation::SubmitError::Overloaded(_))
		));

		assert!(operations.cancel(key).await);

		assert_eq!(handle.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (key, Outcome::Cancelled));

		eventually(|| release_tx.is_closed()).await;

		assert!(release_tx.send(Ok(9)).is_err());

		let next_handle = tokio::time::timeout(
			Duration::from_secs(5),

			operations.submit(async { Ok::<u32, String>(3) }),
		)
		.await
		.expect("cancelled task released its permit")
		.unwrap();

		let next_key = next_handle.key();

		assert_eq!(next_handle.wait().await, Ok(3));

		assert_eq!(next(&mut events).await, (next_key, Outcome::Completed(3)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 2);

		assert_eq!(snapshot.cancelled.Value(), 1);

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.rejected.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.stale_completions.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Huge_Timeout_Is_Treated_As_No_Deadline() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		// A timeout whose deadline would overflow the monotonic clock must not
		// panic; it behaves as an unbounded operation.
		let handle = operations
			.submit_timeout(async { Ok::<u32, String>(11) }, Duration::MAX)
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(handle.wait().await, Ok(11));

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(11)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 1);

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.timed_out.Value(), 0);

		assert_eq!(snapshot.active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}
