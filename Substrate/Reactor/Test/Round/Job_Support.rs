//! # Reactor::Test::Round::Job_Support: shared runtime and harness for job suites
//!
//! ## Contract
//!
//! - `runtime()` MUST return one shared multi-thread Tokio runtime for the job
//!   suites, so spawned sessions and operations outlive individual `block_on`
//!   calls.
//! - `start<K, T, E>(options)` MUST spawn a broker whose sink forwards every
//!   `Job::Event<K>` into an unbounded test-only receiver.
//! - `next` MUST await the next event with a bounded deadline; `eventually`
//!   MUST poll a condition for a bounded number of short sleeps; `wait_for`
//!   MUST await a subscribed snapshot matching a predicate within a deadline.
//!
//! ## Limits
//!
//! - Test support only: the shared runtime lives for the test process, and the
//!   event sink is an unbounded channel rather than a `Port`.

use std::{sync::OnceLock, time::Duration};

use ::Reactor::Job::{Event, Handle, Options, Snapshot};

use tokio::sync::{mpsc, watch};

/// One shared multi-thread Tokio runtime for the job suites.
pub fn runtime() -> &'static tokio::runtime::Runtime {

	static RUNTIME:OnceLock<tokio::runtime::Runtime> = OnceLock::new();

	RUNTIME.get_or_init(|| {
		tokio::runtime::Builder::new_multi_thread()
			.worker_threads(2)
			.enable_all()
			.build()
			.expect("shared job test runtime builds")
	})
}

/// Spawn a broker whose sink forwards events into an unbounded test receiver.
pub fn start<K, T, E>(
	options:Options,
) -> (
	Handle<K, T, E>,

	mpsc::UnboundedReceiver<Event<K, E>>,

	tokio::task::JoinHandle<()>,
)

where
	K: Clone + Eq + std::hash::Hash + Send + Sync + 'static,

	T: Clone + Send + 'static,

	E: Clone + Send + Sync + 'static, {

	let (sender, receiver) = mpsc::unbounded_channel();

	let (handle, task) = ::Reactor::Job::start(options, move |event| {
		let _ = sender.send(event);
	});

	(handle, receiver, task)
}

/// Await the next job event, panicking after a generous deadline.
pub async fn next<K, E>(
	receiver:&mut mpsc::UnboundedReceiver<Event<K, E>>,
) -> Event<K, E> {

	tokio::time::timeout(Duration::from_secs(5), receiver.recv())
		.await
		.expect("job event within the deadline")
		.expect("job sink still open")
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

/// Await a published snapshot that satisfies `condition`.
pub async fn wait_for<K, E>(
	view:&mut watch::Receiver<std::sync::Arc<Snapshot<K, E>>>,

	condition:impl Fn(&Snapshot<K, E>) -> bool,
) where
	K: Clone + Send + Sync + 'static,

	E: Send + Sync + 'static, {

	let _ = tokio::time::timeout(
		Duration::from_secs(5),

		view.wait_for(|snapshot| condition(snapshot)),
	)
	.await
	.expect("snapshot within the deadline")
	.expect("snapshot view still open");
}
