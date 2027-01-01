//! # Reactor::Test::Round::Job_Broker_Coalesces_And_Replies: shared single-flight replies
//!
//! ## Contract
//!
//! - Duplicate `submit` calls for one live key MUST coalesce onto the first
//!   flight: the factory runs once, the job is admitted once, every waiter
//!   receives the same cloned result, and the snapshot counts one submission,
//!   one coalescing and one settlement.
//! - Different keys MUST run as independent flights up to the permit bound.
//! - A settled result MUST NOT be cached: submitting the same key after
//!   settlement starts a new flight and runs the factory again.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime with channel gates for deterministic
//!   ordering; no fixed sleeps decide an assertion.

use std::{
	sync::{
		Arc,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use ::Reactor::Job::{CancelToken, Event, Options, RecordCause, RecordKind};
use tokio::sync::oneshot;

use super::Job_Support::{next, runtime, start};

#[test]
fn Coalesces_Duplicate_Key_Into_One_Flight_And_Replies_To_Every_Waiter() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options::default());

		let calls = Arc::new(AtomicUsize::new(0));

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) = oneshot::channel::<u32>();

		let first_calls = Arc::clone(&calls);

		let first = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						let first_calls = Arc::clone(&first_calls);

						async move {
							first_calls.fetch_add(1, Ordering::SeqCst);

							let _ = started_tx.send(());

							let value = release_rx.await.unwrap_or(0);

							Ok::<u32, String>(value)
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), started_rx)
			.await
			.expect("first job started")
			.expect("started signal");

		let op = match next(&mut events).await {
			Event::Started { key, op, generation } => {
				assert_eq!(key, "alpha");

				assert_eq!(generation, 0);

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		let second_calls = Arc::clone(&calls);

		let second = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						let second_calls = Arc::clone(&second_calls);

						async move {
							second_calls.fetch_add(1, Ordering::SeqCst);

							Ok::<u32, String>(999)
						}
					})
					.await
			})
		};

		assert_eq!(
			next(&mut events).await,
			Event::Coalesced { key: "alpha", op }
		);

		// The second caller joined the live flight without a second permit or
		// a second factory invocation.
		assert_eq!(calls.load(Ordering::SeqCst), 1);

		let during = handle.snapshot();

		assert_eq!(during.in_flight, 1);

		assert_eq!(during.counters.submitted.Value(), 1);

		assert_eq!(during.counters.coalesced.Value(), 1);

		release_tx.send(41).unwrap();

		assert_eq!(first.await.unwrap(), Ok(41));

		assert_eq!(second.await.unwrap(), Ok(41));

		assert_eq!(calls.load(Ordering::SeqCst), 1);

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op,
				kind: RecordKind::Completed,
				cause: RecordCause::Completed,
				error: None,
			}
		);

		let view = handle.snapshot();

		assert_eq!(view.in_flight, 0);

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.counters.coalesced.Value(), 1);

		assert_eq!(view.counters.completed.Value(), 1);

		assert_eq!(view.ledger.len(), 1);

		assert_eq!(view.ledger[0].key, Some("alpha"));

		assert_eq!(view.ledger[0].op, Some(op));

		assert_eq!(view.ledger[0].generation, 0);

		assert_eq!(view.ledger[0].kind, RecordKind::Completed);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Different_Keys_Run_Independently_And_Settled_Results_Are_Not_Cached() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 2,
				..Options::default()
			});

		let (left_started_tx, left_started_rx) = oneshot::channel();

		let (right_started_tx, right_started_rx) = oneshot::channel();

		let (left_release_tx, left_release_rx) = oneshot::channel::<u32>();

		let (right_release_tx, right_release_rx) = oneshot::channel::<u32>();

		let left = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("left", move |_token: CancelToken| {
						async move {
							let _ = left_started_tx.send(());

							Ok::<u32, String>(
								left_release_rx.await.unwrap_or(0),
							)
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), left_started_rx)
			.await
			.expect("left started")
			.expect("left signal");

		let right = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("right", move |_token: CancelToken| {
						async move {
							let _ = right_started_tx.send(());

							Ok::<u32, String>(
								right_release_rx.await.unwrap_or(0),
							)
						}
					})
					.await
			})
		};

		tokio::time::timeout(Duration::from_secs(5), right_started_rx)
			.await
			.expect("right started")
			.expect("right signal");

		// Both distinct keys are admitted concurrently, up to the permit bound.
		assert_eq!(handle.snapshot().in_flight, 2);

		let first_event = next(&mut events).await;

		let second_event = next(&mut events).await;

		let mut started_keys = Vec::new();

		for event in [first_event, second_event] {
			match event {
				Event::Started { key, .. } => started_keys.push(key),

				other => panic!("expected Started, got {other:?}"),
			}
		}

		started_keys.sort();

		assert_eq!(started_keys, vec!["left", "right"]);

		left_release_tx.send(11).unwrap();

		right_release_tx.send(22).unwrap();

		assert_eq!(left.await.unwrap(), Ok(11));

		assert_eq!(right.await.unwrap(), Ok(22));

		let mut settled = Vec::new();

		for _ in 0..2 {
			match next(&mut events).await {
				Event::Settled { key, kind, .. } => {
					assert_eq!(kind, RecordKind::Completed);

					settled.push(key);
				},

				other => panic!("expected Settled, got {other:?}"),
			}
		}

		settled.sort();

		assert_eq!(settled, vec!["left", "right"]);

		// A settled result is not cached: the same key starts a new flight.
		let calls = Arc::new(AtomicUsize::new(0));

		let first_calls = Arc::clone(&calls);

		assert_eq!(
			handle
				.submit("alpha", move |_token: CancelToken| {
					let first_calls = Arc::clone(&first_calls);

					async move {
						first_calls.fetch_add(1, Ordering::SeqCst);

						Ok::<u32, String>(1)
					}
				})
				.await,
			Ok(1)
		);

		let second_calls = Arc::clone(&calls);

		assert_eq!(
			handle
				.submit("alpha", move |_token: CancelToken| {
					let second_calls = Arc::clone(&second_calls);

					async move {
						second_calls.fetch_add(1, Ordering::SeqCst);

						Ok::<u32, String>(2)
					}
				})
				.await,
			Ok(2)
		);

		assert_eq!(calls.load(Ordering::SeqCst), 2);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 4);

		assert_eq!(view.counters.completed.Value(), 4);

		assert_eq!(view.counters.coalesced.Value(), 0);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}
