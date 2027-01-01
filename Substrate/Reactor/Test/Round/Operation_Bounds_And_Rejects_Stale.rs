//! # Reactor::Test::Round::Operation_Bounds_And_Rejects_Stale: admission bounds and stale keys
//!
//! ## Contract
//!
//! - With `max_in_flight` permits taken, `try_submit` MUST return
//!   `SubmitError::Overloaded` with the unstarted future and count `rejected`;
//!   the refused future MUST NOT have run.
//! - `submit` MUST wait for a permit instead of refusing, and MUST NOT be
//!   admitted while the bound is full.
//! - `complete(key, outcome)` MUST deliver an external outcome for a live key,
//!   drop a still-running future, and reply once.
//! - A late completion for a cancelled key MUST be rejected as `Stale` even
//!   after the slab slot has been reused by a newer operation; it MUST NOT
//!   reply, route or alias the new occupant, and MUST count
//!   `stale_completions`.
//! - A second settlement for an already-settled key MUST be stale too.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime; the waiter assertion uses a short
//!   sleep only to show that a blocked `submit` has not been admitted.

use std::time::Duration;

use ::Reactor::Operation::{
	CompletionStatus,
	OperationError,
	Outcome,
	SubmitError,
};

use super::Operation_Support::{eventually, forward, next, runtime};

#[test]
fn Try_Submit_Is_Overloaded_At_The_Bound_And_Submit_Waits() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let first = operations
			.try_submit(std::future::pending::<Result<u32, String>>())
			.unwrap();

		let second = operations
			.try_submit(std::future::pending::<Result<u32, String>>())
			.unwrap();

		let first_key = first.key();

		let second_key = second.key();

		assert_eq!(operations.in_flight(), 2);

		assert_eq!(operations.max_in_flight(), 2);

		let future = match operations.try_submit(async { Ok::<u32, String>(9) })

		{
			Err(SubmitError::Overloaded(future)) => future,

			_ => panic!("the third concurrent try_submit must be overloaded"),
		};

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 2);

		assert_eq!(snapshot.rejected.Value(), 1);

		assert_eq!(snapshot.active.Value(), 2);

		assert_eq!(operations.in_flight(), 2);

		// The refused future never ran and still runs when the caller polls it.
		assert_eq!(future.await, Ok(9));

		let waiting_operations = operations.clone();

		let waiter = tokio::spawn(async move {
			waiting_operations.submit(async { Ok::<u32, String>(10) }).await
		});

		// The waiter blocks on the permit; the runtime buffers no task or
		// future.
		tokio::time::sleep(Duration::from_millis(20)).await;

		assert_eq!(operations.metrics().submitted.Value(), 2);

		assert_eq!(operations.metrics().rejected.Value(), 1);

		assert_eq!(operations.in_flight(), 2);

		assert!(operations.cancel(first_key).await);

		assert_eq!(first.wait().await, Err(OperationError::Cancelled));

		let third = tokio::time::timeout(Duration::from_secs(5), waiter)
			.await
			.expect("waiter admitted after a permit was freed")
			.expect("waiter task completed")
			.expect("waiter admission succeeded");

		let third_key = third.key();

		assert_eq!(third.wait().await, Ok(10));

		assert!(operations.cancel(second_key).await);

		assert_eq!(second.wait().await, Err(OperationError::Cancelled));

		let mut delivered = vec![
			next(&mut events).await,
			next(&mut events).await,
			next(&mut events).await,
		];

		let mut expected = vec![
			(first_key, Outcome::Cancelled),
			(second_key, Outcome::Cancelled),
			(third_key, Outcome::Completed(10)),
		];

		delivered.sort_by_key(|(key, _)| format!("{key:?}"));

		expected.sort_by_key(|(key, _)| format!("{key:?}"));

		assert_eq!(delivered, expected);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted.Value(), 3);

		assert_eq!(snapshot.rejected.Value(), 1);

		assert_eq!(snapshot.cancelled.Value(), 2);

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Stale_Completion_Is_Ignored_After_Slot_Reuse() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 1);

		let first = operations
			.submit(std::future::pending::<Result<u32, String>>())
			.await
			.unwrap();

		let old_key = first.key();

		assert!(operations.cancel(old_key).await);

		assert_eq!(first.wait().await, Err(OperationError::Cancelled));

		assert_eq!(next(&mut events).await, (old_key, Outcome::Cancelled));

		// The slab slot is free again; the next admission reuses it with a
		// newer generation.
		let second = operations
			.submit(std::future::pending::<Result<u32, String>>())
			.await
			.unwrap();

		let new_key = second.key();

		assert_ne!(old_key, new_key);

		assert_eq!(operations.in_flight(), 1);

		// A late result for the old key must not reach the caller or the
		// proactor, nor alias the new operation occupying the same slot.
		assert_eq!(
			operations.complete(old_key, Outcome::Completed(99)).await,

			CompletionStatus::Stale
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.stale_completions.Value(), 1);

		assert_eq!(snapshot.completed.Value(), 0);

		assert_eq!(snapshot.active.Value(), 1);

		assert_eq!(operations.in_flight(), 1);

		assert!(events.try_recv().is_err());

		// The new operation is still pending and settles with its own key.
		assert_eq!(
			operations.complete(new_key, Outcome::Completed(7)).await,

			CompletionStatus::Delivered
		);

		assert_eq!(second.wait().await, Ok(7));

		assert_eq!(next(&mut events).await, (new_key, Outcome::Completed(7)));

		// A second settlement for the new key is stale too: no double reply
		// and no second completion.
		assert_eq!(
			operations.complete(new_key, Outcome::Completed(8)).await,

			CompletionStatus::Stale
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.stale_completions.Value(), 2);

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.submitted.Value(), 2);

		assert!(events.try_recv().is_err());

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn External_Completion_Wins_And_Drops_Running_Future() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(16, 2);

		let (release_tx, release_rx) =
			tokio::sync::oneshot::channel::<Result<u32, String>>();

		let handle = operations
			.submit(async move {
				match release_rx.await {
					Ok(result) => result,

					Err(_) => Ok(0),
				}
			})
			.await
			.unwrap();

		let key = handle.key();

		assert_eq!(
			operations.complete(key, Outcome::Completed(42)).await,

			CompletionStatus::Delivered
		);

		assert_eq!(handle.wait().await, Ok(42));

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(42)));

		eventually(|| release_tx.is_closed()).await;

		// The original future's late result can no longer settle the key.
		assert_eq!(
			operations.complete(key, Outcome::Completed(43)).await,

			CompletionStatus::Stale
		);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.completed.Value(), 1);

		assert_eq!(snapshot.stale_completions.Value(), 1);

		assert_eq!(snapshot.active.Value(), 0);

		assert_eq!(snapshot.submitted.Value(), 1);

		assert!(events.try_recv().is_err());

		drop(operations);

		task.await.unwrap();
	});
}
