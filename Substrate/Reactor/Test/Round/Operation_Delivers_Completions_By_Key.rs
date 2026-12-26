//! # Reactor::Test::Round::Operation_Delivers_Completions_By_Key: typed completion delivery
//!
//! ## Contract
//!
//! - A submitted future MUST be registered under a fresh `RequestKey`, spawn on
//!   the current runtime, reply its result to the caller and send one
//!   `Completion { key, outcome }` to the proactor.
//! - Success and failure MUST settle as `Completed(value)` and `Failed(error)`
//!   with the caller receiving `Ok(value)` and
//!   `Err(OperationError::Failed(error))`.
//! - Completions MUST arrive in settlement order; each key MUST correlate with
//!   exactly one outcome.
//! - `detach` MUST let an operation complete and route its completion without a
//!   caller and without counting it as cancelled.
//! - A closed completion mailbox MUST refuse admission with
//!   `SubmitError::Closed` and the unstarted future.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime; ordering is asserted only where the
//!   test holds a gate over the earlier-settling operation.

use std::sync::Arc;

use ::Reactor::Operation::{OperationError, Outcome, SubmitError};

use tokio::sync::Notify;

use super::Operation_Support::{eventually, forward, next, runtime};

#[test]
fn Delivers_Success_And_Failure_By_Key() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 8);

		let success =
			operations.submit(async { Ok::<u32, String>(7) }).await.unwrap();

		let failure = operations
			.submit(async { Err::<u32, String>("boom".to_owned()) })
			.await
			.unwrap();

		let success_key = success.key();

		let failure_key = failure.key();

		assert_ne!(success_key, failure_key);

		assert_eq!(success.wait().await, Ok(7));

		assert_eq!(
			failure.wait().await,

			Err(OperationError::Failed("boom".to_owned()))
		);

		let first = next(&mut events).await;

		let second = next(&mut events).await;

		let delivered = [first, second];

		let success_completion = delivered
			.iter()
			.find(|(key, _)| *key == success_key)
			.expect("success completion keyed by the submitted key");

		assert_eq!(success_completion.1, Outcome::Completed(7));

		let failure_completion = delivered
			.iter()
			.find(|(key, _)| *key == failure_key)
			.expect("failure completion keyed by the submitted key");

		assert_eq!(failure_completion.1, Outcome::Failed("boom".to_owned()));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 2);

		assert_eq!(snapshot.active, 0);

		assert_eq!(snapshot.completed, 1);

		assert_eq!(snapshot.failed, 1);

		assert_eq!(snapshot.cancelled, 0);

		assert_eq!(snapshot.timed_out, 0);

		assert_eq!(snapshot.stale_completions, 0);

		drop(operations);

		task.await.unwrap();

		assert!(events.recv().await.is_none());
	});
}

#[test]
fn Routes_Completions_In_Settlement_Order() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 8);

		let gate = Arc::new(Notify::new());

		let waiting_gate = gate.clone();

		let waiting = operations
			.submit(async move {
				waiting_gate.notified().await;

				Ok::<u32, String>(1)
			})
			.await
			.unwrap();

		let waiting_key = waiting.key();

		let immediate =
			operations.submit(async { Ok::<u32, String>(2) }).await.unwrap();

		let immediate_key = immediate.key();

		let first = next(&mut events).await;

		assert_eq!(first, (immediate_key, Outcome::Completed(2)));

		assert_eq!(operations.in_flight(), 1);

		assert!(events.try_recv().is_err());

		gate.notify_one();

		let second = next(&mut events).await;

		assert_eq!(second, (waiting_key, Outcome::Completed(1)));

		assert_eq!(waiting.wait().await, Ok(1));

		assert_eq!(immediate.wait().await, Ok(2));

		assert!(events.try_recv().is_err());

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Detach_Lets_Completion_Route_Without_Caller() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(64, 4);

		let handle =
			operations.submit(async { Ok::<u32, String>(11) }).await.unwrap();

		let key = handle.key();

		handle.detach();

		assert_eq!(next(&mut events).await, (key, Outcome::Completed(11)));

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 1);

		assert_eq!(snapshot.completed, 1);

		assert_eq!(snapshot.cancelled, 0);

		assert_eq!(snapshot.active, 0);

		drop(operations);

		task.await.unwrap();
	});
}

#[test]
fn Closed_Mailbox_Refuses_Admission() {

	runtime().block_on(async {
		let (operations, mut events, task) = forward::<u32, String>(8, 4);

		task.abort();

		let _ = task.await;

		eventually(|| operations.is_closed()).await;

		let refused = operations.try_submit(async { Ok::<u32, String>(1) });

		let future = match refused {
			Err(SubmitError::Closed(future)) => future,

			_ => panic!("a closed mailbox refuses try_submit"),
		};

		assert_eq!(future.await, Ok(1));

		let refused = operations.submit(async { Ok::<u32, String>(2) }).await;

		let future = match refused {
			Err(SubmitError::Closed(future)) => future,

			_ => panic!("a closed mailbox refuses submit"),
		};

		assert_eq!(future.await, Ok(2));

		assert_eq!(operations.in_flight(), 0);

		let snapshot = operations.metrics();

		assert_eq!(snapshot.submitted, 0);

		assert_eq!(snapshot.rejected, 0);

		assert_eq!(snapshot.active, 0);

		assert!(events.try_recv().is_err());
	});
}
