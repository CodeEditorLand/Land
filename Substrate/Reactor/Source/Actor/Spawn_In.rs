//! # Reactor::Actor::Spawn_In: spawn a reactor into an existing JoinSet
//!
//! ## Contract
//!
//! - `spawn_in(reactor, capacity, sink, tasks)` MUST create a bounded command
//!   port of `capacity` (at least one), spawn the batching runner into `tasks`,
//!   and return its `ReactorHandle` together with the spawned task's
//!   `AbortHandle`.
//! - The runner MUST behave exactly like `Actor::spawn`: FIFO batches of at
//!   most 64, `reactor.handle` per command, outbox events to `sink` in order.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise.
//! - Ownership of the task belongs to `tasks` (for example a `Supervisor` or a
//!   `tokio::task::JoinSet`); dropping that set aborts the runner.
//! - The reactor task ends when every `ReactorHandle` clone is dropped and the
//!   queued commands have been handled.

use super::{Outbox, Reactor, ReactorHandle};

/// Spawn a reactor runner into an existing `JoinSet`.
pub fn spawn_in<R, S>(
	mut reactor:R,

	capacity:usize,

	sink:S,

	tasks:&mut tokio::task::JoinSet<()>,
) -> (ReactorHandle<R::Command>, tokio::task::AbortHandle)
where
	R: Reactor,
	S: FnMut(R::Event) + Send + 'static, {
	let (port, receiver) = crate::bounded::<R::Command>(capacity);

	let handle = ReactorHandle { port };

	let abort = tasks.spawn(super::Runner::run::<R::Command, R::Event, _, _>(
		move |command:R::Command, out:&mut Outbox<R::Event>| {
			reactor.handle(command, out)
		},
		receiver,
		sink,
	));

	(handle, abort)
}
