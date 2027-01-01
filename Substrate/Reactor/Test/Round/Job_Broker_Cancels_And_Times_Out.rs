//! # Reactor::Test::Round::Job_Broker_Cancels_And_Times_Out: deadlines and cancellation
//!
//! ## Contract
//!
//! - A zero timeout MUST settle the flight `TimedOut` without polling the job
//!   future, reply `JobError::TimedOut`, record `RecordKind::TimedOut`, count
//!   `timed_out` and emit one `Settled` event.
//! - A finite timeout MUST drop the job future, signal the cooperative
//!   `CancelToken`, release the permit and let the same key run again.
//! - `cancel(op)` MUST cancel a live operation by its generational key and
//!   return `true`; a stale key MUST return `false` without affecting a newer
//!   flight, and `cancel_key` MUST cancel by logical key.
//! - `cancel_all` MUST cancel every live flight and return their count.
//! - A panicking job MUST settle `Cancelled` without leaking its slot or
//!   permit, and the broker MUST keep serving later jobs.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime; the finite timeout is short (25 ms)
//!   and assertions wait on channel/token signals with bounded polling.

use std::{
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use ::Reactor::Job::{
	CancelToken,
	Event,
	JobError,
	Options,
	RecordCause,
	RecordKind,
};
use tokio::sync::oneshot;

use super::Job_Support::{eventually, next, runtime, start};

#[test]
fn Zero_Timeout_Settles_TimedOut_Without_Polling_The_Job() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				timeout: Duration::ZERO,
				max_in_flight: 1,
				..Options::default()
			});

		let polled = Arc::new(AtomicBool::new(false));

		let job_polled = Arc::clone(&polled);

		let result = handle
			.submit("alpha", move |_token: CancelToken| {
				let job_polled = Arc::clone(&job_polled);

				async move {
					job_polled.store(true, Ordering::SeqCst);

					Ok::<u32, String>(1)
				}
			})
			.await;

		assert_eq!(result, Err(JobError::TimedOut));

		assert!(!polled.load(Ordering::SeqCst));

		let op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "alpha");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op,
				kind: RecordKind::TimedOut,
				cause: RecordCause::TimedOut,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.counters.timed_out.Value(), 1);

		assert_eq!(view.counters.completed.Value(), 0);

		assert_eq!(view.in_flight, 0);

		assert_eq!(view.ledger.len(), 1);

		assert_eq!(view.ledger[0].kind, RecordKind::TimedOut);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Timeout_Signals_Cooperative_Token_And_Reclaims_The_Permit() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				timeout: Duration::from_millis(25),
				max_in_flight: 1,
				..Options::default()
			});

		let seen: Arc<Mutex<Option<CancelToken>>> = Arc::new(Mutex::new(None));

		let seen_in_job = Arc::clone(&seen);

		let (started_tx, started_rx) = oneshot::channel();

		let result = handle
			.submit("alpha", move |token: CancelToken| {
				*seen_in_job.lock().unwrap() = Some(token.clone());

				async move {
					let _ = started_tx.send(());

					std::future::pending::<Result<u32, String>>().await
				}
			})
			.await;

		assert_eq!(result, Err(JobError::TimedOut));

		tokio::time::timeout(Duration::from_secs(5), started_rx)
			.await
			.expect("job started")
			.expect("started signal");

		// Dropping the timed-out job future arms the cooperative token.
		eventually(|| {
			seen.lock()
				.unwrap()
				.as_ref()
				.is_some_and(|token| token.is_cancelled())
		})
		.await;

		eventually(|| {
			handle
				.snapshot()
				.runtime
				.is_some_and(|runtime| runtime.active.Value() == 0)
		})
		.await;

		let op = match next(&mut events).await {
			Event::Started { op, .. } => op,

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op,
				kind: RecordKind::TimedOut,
				cause: RecordCause::TimedOut,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.timed_out.Value(), 1);

		assert_eq!(view.in_flight, 0);

		// The permit was reclaimed, so the same key is admitted again.
		assert_eq!(
			handle
				.submit("alpha", |_token: CancelToken| {
					async { Ok::<u32, String>(8) }
				})
				.await,
			Ok(8)
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 2);

		assert_eq!(view.counters.completed.Value(), 1);

		assert_eq!(
			view.ledger.iter().map(|row| row.kind).collect::<Vec<_>>(),
			vec![RecordKind::TimedOut, RecordKind::Completed]
		);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Cancel_By_Operation_Key_And_Logical_Key_Rejects_Stale_Keys() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 1,
				..Options::default()
			});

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

		assert_eq!(handle.cancel(op).await, Ok(true));

		assert_eq!(waiter.await.unwrap(), Err(JobError::Cancelled));

		eventually(|| release_tx.is_closed()).await;

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op,
				kind: RecordKind::Cancelled,
				cause: RecordCause::Cancelled,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.counters.cancelled.Value(), 1);

		assert_eq!(view.in_flight, 0);

		// A stale operation key is rejected without counting another outcome.
		assert_eq!(handle.cancel(op).await, Ok(false));

		assert_eq!(handle.snapshot().counters.cancelled.Value(), 1);

		assert_eq!(handle.snapshot().counters.stale.Value(), 0);

		// Cancelling an unknown logical key reports false.
		assert_eq!(handle.cancel_key("missing").await, Ok(false));

		// A new flight reuses the logical key but gets a fresh operation key.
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

		let new_op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "alpha");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_ne!(new_op, op);

		// The stale key cannot cancel the newer flight.
		assert_eq!(handle.cancel(op).await, Ok(false));

		assert_eq!(handle.snapshot().in_flight, 1);

		assert_eq!(handle.cancel_key("alpha").await, Ok(true));

		assert_eq!(waiter.await.unwrap(), Err(JobError::Cancelled));

		eventually(|| release_tx.is_closed()).await;

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op: new_op,
				kind: RecordKind::Cancelled,
				cause: RecordCause::Cancelled,
				error: None,
			}
		);

		assert_eq!(handle.snapshot().counters.cancelled.Value(), 2);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Cancel_All_Cancels_Every_Live_Flight() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 2,
				..Options::default()
			});

		let mut waiters = Vec::new();

		let mut started_ops = Vec::new();

		for key in ["left", "right"] {
			let (started_tx, started_rx) = oneshot::channel();

			let handle_for_task = handle.clone();

			waiters.push(tokio::spawn(async move {
				handle_for_task
					.submit(key, move |_token: CancelToken| {
						async move {
							let _ = started_tx.send(());

							std::future::pending::<Result<u32, String>>().await
						}
					})
					.await
			}));

			tokio::time::timeout(Duration::from_secs(5), started_rx)
				.await
				.expect("job started")
				.expect("started signal");

			match next(&mut events).await {
				Event::Started { key: started, op, .. } => {
					assert_eq!(started, key);

					started_ops.push(op);
				},

				other => panic!("expected Started, got {other:?}"),
			}
		}

		assert_eq!(handle.snapshot().in_flight, 2);

		assert_eq!(handle.cancel_all().await, Ok(2));

		for waiter in waiters {
			assert_eq!(waiter.await.unwrap(), Err(JobError::Cancelled));
		}

		let mut settled = Vec::new();

		for _ in 0..2 {
			match next(&mut events).await {
				Event::Settled { key, kind, .. } => {
					assert_eq!(kind, RecordKind::Cancelled);

					settled.push(key);
				},

				other => panic!("expected Settled, got {other:?}"),
			}
		}

		settled.sort();

		assert_eq!(settled, vec!["left", "right"]);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 2);

		assert_eq!(view.counters.cancelled.Value(), 2);

		assert_eq!(view.in_flight, 0);

		assert_eq!(handle.cancel_all().await, Ok(0));

		assert_eq!(started_ops.len(), 2);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Panicking_Job_Settles_Cancelled_And_Broker_Keeps_Serving() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options::default());

		let result = handle
			.submit("boom", |_token: CancelToken| {
				async move {
					std::future::poll_fn(
						|_| -> std::task::Poll<Result<u32, String>> {
							panic!("job exploded")
						},
					)
					.await
				}
			})
			.await;

		assert_eq!(result, Err(JobError::Cancelled));

		let op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "boom");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "boom",
				op,
				kind: RecordKind::Cancelled,
				cause: RecordCause::Cancelled,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.cancelled.Value(), 1);

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.in_flight, 0);

		// The panicking job did not leak its slot or permit.
		assert_eq!(
			handle
				.submit("ok", |_token: CancelToken| {
					async { Ok::<u32, String>(3) }
				})
				.await,
			Ok(3)
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 2);

		assert_eq!(view.counters.completed.Value(), 1);

		assert_eq!(view.in_flight, 0);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}
