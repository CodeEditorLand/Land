//! # Reactor::Test::Round::Operation_Support: shared runtime and recording proactor
//!
//! ## Contract
//!
//! - `runtime()` MUST return one shared multi-thread Tokio runtime for the
//!   operation suites, so spawned tasks and timers outlive individual
//!   `block_on` calls.
//! - `Forward<T, E>` MUST forward every `Completion<T, E>` as a `(RequestKey,
//!   Outcome<T, E>)` event without changing order.
//! - `forward` MUST wire `Forward` to a fresh `Operations` runtime through
//!   `spawn_operations` and an unbounded test-only event sink.
//! - `next` MUST await the next event with a bounded deadline; `eventually`
//!   MUST poll a condition for a bounded number of short sleeps.
//!
//! ## Limits
//!
//! - Test support only: the shared runtime lives for the test process, and the
//!   event sink is an unbounded channel rather than a `Port`.

use std::{marker::PhantomData, sync::OnceLock, time::Duration};

use ::Reactor::{
	Actor::{Outbox, Proactor},
	Operation::{Completion, Operations, Outcome, spawn_operations},
	RequestKey,
};

use tokio::sync::mpsc;

/// One completion observed at the proactor sink.
pub type Delivered<T, E> = (RequestKey, Outcome<T, E>);

/// The operation runtime, its completion-event receiver and its proactor task.
pub type Harness<T, E> = (
	Operations<T, E>,

	mpsc::UnboundedReceiver<Delivered<T, E>>,

	tokio::task::JoinHandle<()>,
);

/// One shared multi-thread Tokio runtime for the operation suites.
pub fn runtime() -> &'static tokio::runtime::Runtime {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("shared operation test runtime builds")
	})
}

/// A proactor that forwards every completion unchanged to the test sink.
pub struct Forward<T, E>(pub PhantomData<fn() -> (T, E)>);

impl<T, E> Proactor for Forward<T, E>
where
	T: Send + 'static,

	E: Send + 'static,

{

	type Completion = Completion<T, E>;

	type Event = Delivered<T, E>;

	fn completed(
		&mut self,

		completion:Completion<T, E>,

		out:&mut Outbox<Delivered<T, E>>,
	) {
		out.push((completion.key, completion.outcome));
	}
}

/// Spawn `Forward<T, E>` with the given mailbox capacity and in-flight bound.
pub fn forward<T, E>(capacity:usize, max_in_flight:usize) -> Harness<T, E>
where
	T: Clone + Send + 'static,

	E: Clone + Send + 'static, {

	let (sender, receiver) = mpsc::unbounded_channel();

	let (operations, task) = spawn_operations(
		Forward::<T, E>(PhantomData),

		capacity,

		max_in_flight,

		move |event| {
			let _ = sender.send(event);
		},
	);

	(operations, receiver, task)
}

/// Await the next completion event, panicking after a generous deadline.
pub async fn next<T, E>(
	receiver:&mut mpsc::UnboundedReceiver<Delivered<T, E>>,
) -> Delivered<T, E> {

	tokio::time::timeout(Duration::from_secs(5), receiver.recv())
		.await
		.expect("completion event within the deadline")
		.expect("proactor sink still open")
}

/// Poll `condition` with short sleeps for a bounded number of iterations.
pub async fn eventually(mut condition:impl FnMut() -> bool) {

	for _ in 0..2000 {
		if condition() {
			return;
		}

		tokio::time::sleep(Duration::from_millis(1)).await;
	}

	panic!("condition did not hold within the bounded wait");
}
