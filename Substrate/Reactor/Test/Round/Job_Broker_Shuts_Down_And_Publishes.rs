//! # Reactor::Test::Round::Job_Broker_Shuts_Down_And_Publishes: shutdown, snapshots and ledger
//!
//! ## Contract
//!
//! - Dropping the last `Handle` MUST send graceful shutdown: the session marks
//!   itself closed, bumps the generation, emits `Event::Shutdown`, publishes
//!   the closed snapshot (`runtime: None`) and its task ends.
//! - Explicit `shutdown()` MUST supersede live flights with
//!   `JobError::Shutdown`, reply to every waiter, record `Invalidated`, abort
//!   forwarding, refuse new submissions with `JobError::Closed` (recording
//!   `Rejected`), keep control commands well-behaved and be idempotent.
//! - `subscribe()` MUST observe snapshots through `Latest`; the ledger MUST be
//!   bounded by `options.ledger` with oldest rows evicted and counted in
//!   `ledger_dropped`.
//! - A job error MUST map to `JobError::Failed` and `RecordKind::Failed`.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime; shutdown completion is awaited via
//!   the returned `JoinHandle` with a bounded deadline.

use std::time::Duration;

use ::Reactor::Job::{
	CancelToken,
	Event,
	JobError,
	Options,
	RecordCause,
	RecordKind,
	RejectReason,
};
use tokio::sync::oneshot;

use super::Job_Support::{eventually, next, runtime, start, wait_for};

#[test]
fn Dropping_Last_Handle_Shuts_Down_Gracefully_And_Ends_The_Session() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options::default());

		let mut view = handle.subscribe();

		assert_eq!(
			handle
				.submit("alpha", |_token: CancelToken| {
					async { Ok::<u32, String>(3) }
				})
				.await,
			Ok(3)
		);

		let _started = next(&mut events).await;

		let _settled = next(&mut events).await;

		wait_for(&mut view, |snapshot| {
			snapshot.counters.completed.Value() == 1
		})
		.await;

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");

		assert_eq!(next(&mut events).await, Event::Shutdown { cancelled: 0 });

		let final_view = view.borrow().clone();

		assert!(final_view.closed);

		assert_eq!(final_view.generation, 1);

		assert_eq!(final_view.in_flight, 0);

		assert_eq!(final_view.counters.completed.Value(), 1);

		assert_eq!(final_view.counters.invalidated.Value(), 0);

		assert_eq!(final_view.runtime, None);

		assert_eq!(
			final_view.ledger.iter().map(|row| row.kind).collect::<Vec<_>>(),
			vec![RecordKind::Completed]
		);
	});
}

#[test]
fn Explicit_Shutdown_Supersedes_Flights_And_Refuses_New_Submissions() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 2,
				..Options::default()
			});

		let mut view = handle.subscribe();

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) = oneshot::channel::<u32>();

		let waiter = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						async move {
							let _ = started_tx.send(());

							Ok::<u32, String>(release_rx.await.unwrap_or(0))
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), started_rx)
			.await
			.expect("job started")
			.expect("started signal");

		let op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "alpha");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		wait_for(&mut view, |snapshot| snapshot.in_flight == 1).await;

		assert_eq!(handle.shutdown().await, Ok(()));

		assert_eq!(waiter.await.unwrap(), Err(JobError::Shutdown));

		assert_eq!(next(&mut events).await, Event::Shutdown { cancelled: 1 });

		wait_for(&mut view, |snapshot| snapshot.closed).await;

		let closed_view = handle.snapshot();

		assert!(closed_view.closed);

		assert!(handle.is_closed());

		assert_eq!(closed_view.generation, 1);

		assert_eq!(closed_view.in_flight, 0);

		assert_eq!(closed_view.counters.invalidated.Value(), 1);

		assert_eq!(closed_view.runtime, None);

		assert_eq!(
			closed_view.ledger.iter().map(|row| row.kind).collect::<Vec<_>>(),
			vec![RecordKind::Invalidated]
		);

		assert_eq!(closed_view.ledger[0].key, Some("alpha"));

		assert_eq!(closed_view.ledger[0].op, Some(op));

		assert_eq!(closed_view.ledger[0].cause, RecordCause::Shutdown);

		assert_eq!(closed_view.ledger[0].error, None);

		// New submissions are refused as closed and never run their factory.
		assert_eq!(
			handle
				.submit("beta", |_token: CancelToken| {
					async { Ok::<u32, String>(9) }
				})
				.await,
			Err(JobError::Closed)
		);

		assert_eq!(
			next(&mut events).await,
			Event::Rejected { key: "beta", reason: RejectReason::Closed }
		);

		let refused_view = handle.snapshot();

		assert_eq!(refused_view.counters.rejected.Value(), 1);

		assert!(refused_view.ledger.iter().any(|row| {
			row.kind == RecordKind::Rejected
				&& row.key == Some("beta")
				&& row.op.is_none()
		}));

		// Control commands after shutdown stay well-behaved.
		assert_eq!(handle.cancel(op).await, Ok(false));

		assert_eq!(handle.cancel_all().await, Ok(0));

		assert_eq!(handle.invalidate().await, Err(JobError::Closed));

		assert_eq!(handle.shutdown().await, Ok(()));

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");

		eventually(|| release_tx.is_closed()).await;
	});
}

#[test]
fn Publishes_Snapshots_Through_Latest_And_Bounds_The_Ledger() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				ledger: 2,
				max_in_flight: 2,
				..Options::default()
			});

		let mut view = handle.subscribe();

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) = oneshot::channel::<u32>();

		let waiter = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("gated", move |_token: CancelToken| {
						async move {
							let _ = started_tx.send(());

							Ok::<u32, String>(release_rx.await.unwrap_or(0))
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), started_rx)
			.await
			.expect("job started")
			.expect("started signal");

		let _started = next(&mut events).await;

		wait_for(&mut view, |snapshot| {
			snapshot.in_flight == 1 && snapshot.counters.submitted.Value() == 1
		})
		.await;

		release_tx.send(7).unwrap();

		assert_eq!(waiter.await.unwrap(), Ok(7));

		let _settled = next(&mut events).await;

		wait_for(&mut view, |snapshot| {
			snapshot.in_flight == 0 && snapshot.counters.completed.Value() == 1
		})
		.await;

		assert_eq!(
			handle
				.submit("one", |_token: CancelToken| {
					async { Ok::<u32, String>(1) }
				})
				.await,
			Ok(1)
		);

		assert_eq!(
			handle
				.submit("two", |_token: CancelToken| {
					async { Ok::<u32, String>(2) }
				})
				.await,
			Ok(2)
		);

		let view_now = handle.snapshot();

		assert_eq!(view_now.counters.submitted.Value(), 3);

		assert_eq!(view_now.counters.completed.Value(), 3);

		assert_eq!(view_now.ledger.len(), 2);

		assert_eq!(
			view_now
				.ledger
				.iter()
				.map(|row| row.key.clone())
				.collect::<Vec<_>>(),
			vec![Some("one"), Some("two")]
		);

		assert_eq!(view_now.ledger_dropped, 1);

		assert_eq!(view_now.runtime.unwrap().completed.Value(), 3);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Failed_Job_Records_Failed_And_Replies_With_Its_Error() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options::default());

		let result = handle
			.submit("bad", |_token: CancelToken| {
				async { Err::<u32, String>(String::from("boom")) }
			})
			.await;

		assert_eq!(result, Err(JobError::Failed(String::from("boom"))));

		let op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "bad");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "bad",
				op,
				kind: RecordKind::Failed,
				cause: RecordCause::Failed,
				error: Some(String::from("boom")),
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.failed.Value(), 1);

		assert_eq!(view.counters.completed.Value(), 0);

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.in_flight, 0);

		assert_eq!(view.ledger[0].kind, RecordKind::Failed);

		assert_eq!(view.ledger[0].cause, RecordCause::Failed);

		assert_eq!(view.ledger[0].error, Some(String::from("boom")));

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}
