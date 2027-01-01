//! # Reactor::Test::Round::Job_Broker_Invalidates_And_Rejects_Stale: generations and stale keys
//!
//! ## Contract
//!
//! - `invalidate` MUST bump the generation, supersede every live flight with
//!   `JobError::Superseded`, signal its cooperative token, reply to every
//!   waiter, record `RecordKind::Invalidated` at the flight's admission
//!   generation, emit `Event::Invalidated`, and publish the new generation.
//! - A completion for a superseded operation key MUST be recorded `Stale` with
//!   no logical key, counted in `stale`, and never applied to the new
//!   generation.
//! - A new flight in the new generation MUST receive a fresh generational
//!   `RequestKey`; a stale operation key MUST NOT cancel it.
//! - `invalidate` with no live flights MUST still bump the generation and emit
//!   `Invalidated { superseded: 0 }`.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime and channel gates; the late
//!   completion is awaited through bounded polling of the snapshot counter.

use std::time::Duration;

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
fn Invalidate_Supersedes_Live_Flights_And_Late_Completions_Are_Stale() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 2,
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

		let old_op = match next(&mut events).await {
			Event::Started { key, op, generation } => {
				assert_eq!(key, "alpha");

				assert_eq!(generation, 0);

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(handle.invalidate().await, Ok(1));

		assert_eq!(waiter.await.unwrap(), Err(JobError::Superseded));

		assert_eq!(
			next(&mut events).await,
			Event::Invalidated { generation: 1, superseded: 1 }
		);

		// The superseded operation settles as cancelled in the runtime and its
		// late completion is rejected as stale by the new generation.
		eventually(|| handle.snapshot().counters.stale.Value() == 1).await;

		eventually(|| release_tx.is_closed()).await;

		assert_eq!(next(&mut events).await, Event::Stale { op: old_op });

		let view = handle.snapshot();

		assert_eq!(view.generation, 1);

		assert_eq!(view.in_flight, 0);

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.counters.invalidated.Value(), 1);

		assert_eq!(view.counters.stale.Value(), 1);

		assert_eq!(view.counters.completed.Value(), 0);

		assert_eq!(view.counters.cancelled.Value(), 0);

		assert_eq!(
			view.ledger.iter().map(|row| row.kind).collect::<Vec<_>>(),
			vec![RecordKind::Invalidated, RecordKind::Stale]
		);

		assert_eq!(view.ledger[0].key, Some("alpha"));

		assert_eq!(view.ledger[0].op, Some(old_op));

		assert_eq!(view.ledger[0].generation, 0);

		assert_eq!(view.ledger[0].cause, RecordCause::Superseded);

		assert_eq!(view.ledger[1].key, None);

		assert_eq!(view.ledger[1].cause, RecordCause::Stale);

		assert_eq!(view.ledger[1].op, Some(old_op));

		assert_eq!(view.ledger[1].generation, 1);

		// A new flight in the new generation gets a fresh operation key and
		// runs normally.
		assert_eq!(
			handle
				.submit("alpha", |_token: CancelToken| {
					async { Ok::<u32, String>(5) }
				})
				.await,
			Ok(5)
		);

		let new_op = match next(&mut events).await {
			Event::Started { key, op, generation } => {
				assert_eq!(key, "alpha");

				assert_eq!(generation, 1);

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_ne!(new_op, old_op);

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op: new_op,
				kind: RecordKind::Completed,
				cause: RecordCause::Completed,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 2);

		assert_eq!(view.counters.completed.Value(), 1);

		assert_eq!(view.counters.invalidated.Value(), 1);

		assert_eq!(view.counters.stale.Value(), 1);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Invalidate_With_No_Live_Flights_Still_Bumps_The_Generation() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options::default());

		assert_eq!(handle.invalidate().await, Ok(1));

		assert_eq!(
			next(&mut events).await,
			Event::Invalidated { generation: 1, superseded: 0 }
		);

		let view = handle.snapshot();

		assert_eq!(view.generation, 1);

		assert_eq!(view.in_flight, 0);

		assert_eq!(view.counters.invalidated.Value(), 0);

		assert!(view.ledger.is_empty());

		assert_eq!(handle.invalidate().await, Ok(2));

		assert_eq!(
			next(&mut events).await,
			Event::Invalidated { generation: 2, superseded: 0 }
		);

		assert_eq!(handle.snapshot().generation, 2);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Stale_Operation_Key_Cannot_Cancel_A_Newer_Generation_Flight() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 1,
				..Options::default()
			});

		let (first_started_tx, first_started_rx) = oneshot::channel();

		let first_waiter = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						async move {
							let _ = first_started_tx.send(());

							std::future::pending::<Result<u32, String>>().await
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), first_started_rx)
			.await
			.expect("first job started")
			.expect("first started signal");

		let old_op = match next(&mut events).await {
			Event::Started { op, .. } => op,

			other => panic!("expected Started, got {other:?}"),
		};

		assert_eq!(handle.invalidate().await, Ok(1));

		assert_eq!(first_waiter.await.unwrap(), Err(JobError::Superseded));

		assert_eq!(
			next(&mut events).await,
			Event::Invalidated { generation: 1, superseded: 1 }
		);

		eventually(|| handle.snapshot().counters.stale.Value() == 1).await;

		assert_eq!(next(&mut events).await, Event::Stale { op: old_op });

		// Wait until the superseded operation released its permit.
		eventually(|| handle.snapshot().in_flight == 0).await;

		eventually(|| {
			handle
				.snapshot()
				.runtime
				.is_some_and(|runtime| runtime.active.Value() == 0)
		})
		.await;

		let (second_started_tx, second_started_rx) = oneshot::channel();

		let (second_release_tx, second_release_rx) = oneshot::channel::<u32>();

		let second_waiter = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						async move {
							let _ = second_started_tx.send(());

							Ok::<u32, String>(
								second_release_rx.await.unwrap_or(0),
							)
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), second_started_rx)
			.await
			.expect("second job started")
			.expect("second started signal");

		let new_op = match next(&mut events).await {
			Event::Started { generation, op, .. } => {
				assert_eq!(generation, 1);

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		assert_ne!(new_op, old_op);

		// The stale key cannot cancel the newer flight.
		assert_eq!(handle.cancel(old_op).await, Ok(false));

		assert_eq!(handle.snapshot().in_flight, 1);

		assert_eq!(handle.cancel(new_op).await, Ok(true));

		assert_eq!(second_waiter.await.unwrap(), Err(JobError::Cancelled));

		eventually(|| second_release_tx.is_closed()).await;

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

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}
