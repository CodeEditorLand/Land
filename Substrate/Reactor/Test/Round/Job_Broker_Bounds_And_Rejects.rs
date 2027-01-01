//! # Reactor::Test::Round::Job_Broker_Bounds_And_Rejects: permit bounds and overload
//!
//! ## Contract
//!
//! - With every permit held, a submission for a distinct key MUST be refused
//!   immediately with `JobError::Overloaded`, count `rejected`, record a
//!   `Rejected` ledger row with no operation key, emit `Event::Rejected`, and
//!   MUST NOT invoke the refused factory.
//! - A duplicate for the live key MUST still coalesce while the permit pool is
//!   full, because coalescing is checked before permits.
//! - Once a permit is released the refused key MUST be admitted normally.
//! - `Options::normalized` MUST clamp every bound into its documented range.
//!
//! ## Limits
//!
//! - Uses the shared multi-thread runtime and channel gates; the overload
//!   refusal is observed directly from the returned error and snapshot.

use std::{
	sync::{
		Arc,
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
	RejectReason,
};
use tokio::sync::oneshot;

use super::Job_Support::{next, runtime, start};

#[test]
fn Refuses_Distinct_Key_At_Permit_Bound_But_Coalesces_Same_Key() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 1,
				ledger: 8,
				..Options::default()
			});

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) = oneshot::channel::<u32>();

		let first = {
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
			.expect("first job started")
			.expect("started signal");

		let first_op = match next(&mut events).await {
			Event::Started { key, op, .. } => {
				assert_eq!(key, "alpha");

				op
			},

			other => panic!("expected Started, got {other:?}"),
		};

		// Same key while the pool is full coalesces instead of rejecting.
		let second = {
			let handle = handle.clone();

			tokio::spawn(async move {
				handle
					.submit("alpha", move |_token: CancelToken| {
						async move { Ok::<u32, String>(999) }
					})
					.await
			})
		};

		assert_eq!(
			next(&mut events).await,
			Event::Coalesced { key: "alpha", op: first_op }
		);

		// A distinct key is refused immediately without calling its factory.
		let refused_called = Arc::new(AtomicBool::new(false));

		let refused_flag = Arc::clone(&refused_called);

		let refused = handle
			.submit("beta", move |_token: CancelToken| {
				refused_flag.store(true, Ordering::SeqCst);

				async { Ok::<u32, String>(5) }
			})
			.await;

		assert_eq!(refused, Err(JobError::Overloaded));

		assert!(!refused_called.load(Ordering::SeqCst));

		assert_eq!(
			next(&mut events).await,
			Event::Rejected { key: "beta", reason: RejectReason::Overloaded }
		);

		let view = handle.snapshot();

		assert_eq!(view.in_flight, 1);

		assert_eq!(view.max_in_flight, 1);

		assert_eq!(view.counters.submitted.Value(), 1);

		assert_eq!(view.counters.coalesced.Value(), 1);

		assert_eq!(view.counters.rejected.Value(), 1);

		assert!(view.ledger.iter().any(|row| {
			row.kind == RecordKind::Rejected
				&& row.key == Some("beta")
				&& row.op.is_none()
				&& row.generation == 0
		}));

		release_tx.send(21).unwrap();

		assert_eq!(first.await.unwrap(), Ok(21));

		assert_eq!(second.await.unwrap(), Ok(21));

		assert_eq!(
			next(&mut events).await,
			Event::Settled {
				key: "alpha",
				op: first_op,
				kind: RecordKind::Completed,
				cause: RecordCause::Completed,
				error: None,
			}
		);

		// After a permit is released, the refused key is admitted normally.
		assert_eq!(
			handle
				.submit("beta", |_token: CancelToken| {
					async { Ok::<u32, String>(5) }
				})
				.await,
			Ok(5)
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.submitted.Value(), 2);

		assert_eq!(view.counters.completed.Value(), 2);

		assert_eq!(view.counters.rejected.Value(), 1);

		assert_eq!(view.in_flight, 0);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Options_Normalize_Every_Bound() {
	let low = Options {
		capacity: 0,

		completion_capacity: usize::MAX,

		max_in_flight: 0,

		timeout: Duration::from_millis(7),

		ledger: usize::MAX,

		ledger_rejected: false,
	}
	.normalized();

	assert!(!low.ledger_rejected);

	assert_eq!(low.capacity, 1);

	assert_eq!(low.completion_capacity, 4096);

	assert_eq!(low.max_in_flight, 1);

	assert_eq!(low.timeout, Duration::from_millis(7));

	assert_eq!(low.ledger, 1024);

	let high = Options {
		capacity: usize::MAX,

		completion_capacity: 0,

		max_in_flight: usize::MAX,

		timeout: Duration::ZERO,

		ledger: 0,

		ledger_rejected: true,
	}
	.normalized();

	assert!(high.ledger_rejected);

	assert_eq!(high.capacity, 4096);

	assert_eq!(high.completion_capacity, 1);

	assert_eq!(high.max_in_flight, 64);

	assert_eq!(high.timeout, Duration::ZERO);

	assert_eq!(high.ledger, 0);

	let defaults = Options::default();

	assert_eq!(defaults.capacity, 64);

	assert_eq!(defaults.completion_capacity, 64);

	assert_eq!(defaults.max_in_flight, 2);

	assert_eq!(defaults.timeout, Duration::from_secs(3600));

	assert_eq!(defaults.ledger, 32);

	assert!(defaults.ledger_rejected);
}

#[test]
fn Disabling_Rejected_Rows_Keeps_The_Ledger_For_Admitted_Flights_Only() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				max_in_flight: 1,
				ledger: 8,
				ledger_rejected: false,
				..Options::default()
			});

		let (started_tx, started_rx) = oneshot::channel();

		let (release_tx, release_rx) = oneshot::channel::<u32>();

		let first = {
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
			.expect("first job started")
			.expect("started signal");

		let _ = next(&mut events).await;

		assert_eq!(
			handle
				.submit("beta", |_token: CancelToken| {
					async { Ok::<u32, String>(5) }
				})
				.await,
			Err(JobError::Overloaded)
		);

		assert_eq!(
			next(&mut events).await,
			Event::Rejected { key: "beta", reason: RejectReason::Overloaded }
		);

		let view = handle.snapshot();

		assert_eq!(view.counters.rejected.Value(), 1);

		assert!(view.ledger.is_empty());

		release_tx.send(21).unwrap();

		assert_eq!(first.await.unwrap(), Ok(21));

		let view = handle.snapshot();

		assert_eq!(
			view.ledger.iter().map(|row| row.kind).collect::<Vec<_>>(),
			vec![RecordKind::Completed]
		);

		assert_eq!(view.ledger[0].cause, RecordCause::Completed);

		assert_eq!(view.ledger[0].error, None);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}

#[test]
fn Zero_Bounds_Are_Clamped_When_The_Broker_Starts() {
	runtime().block_on(async {
		let (handle, mut events, task) =
			start::<&'static str, u32, String>(Options {
				capacity: 0,
				completion_capacity: 0,
				max_in_flight: 0,
				ledger: 0,
				..Options::default()
			});

		assert_eq!(handle.snapshot().max_in_flight, 1);

		assert_eq!(
			handle
				.submit("alpha", |_token: CancelToken| {
					async { Ok::<u32, String>(4) }
				})
				.await,
			Ok(4)
		);

		let _ = next(&mut events).await;

		let _ = next(&mut events).await;

		let view = handle.snapshot();

		assert_eq!(view.max_in_flight, 1);

		assert_eq!(view.counters.completed.Value(), 1);

		assert!(view.ledger.is_empty());

		assert_eq!(view.ledger_dropped, 1);

		drop(handle);

		tokio::time::timeout(Duration::from_secs(5), task)
			.await
			.expect("session task ends")
			.expect("session task did not panic");
	});
}
