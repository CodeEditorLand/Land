//! # Reactor::Actor::Spawn: spawn a reactor on the current Tokio runtime
//!
//! ## Contract
//!
//! - `spawn(reactor, capacity, sink)` MUST create a bounded command port of
//!   `capacity` (at least one), spawn the batching runner through
//!   `Hosted::Execution::Spawn::Owned` on the current Tokio runtime, and return
//!   its `ReactorHandle` and `JoinHandle`.
//! - The runner MUST call `reactor.handle` for each command and then pass the
//!   batch's outbox events to `sink` in order.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise.
//! - The reactor task ends when every `ReactorHandle` clone is dropped and the
//!   queued commands have been handled.

use super::{Outbox, Reactor, ReactorHandle};

/// Spawn a reactor onto the current Tokio runtime.
pub fn spawn<R, S>(
	mut reactor:R,

	capacity:usize,

	sink:S,
) -> (ReactorHandle<R::Command>, tokio::task::JoinHandle<()>)

where
	R: Reactor,

	S: FnMut(R::Event) + Send + 'static, {

	let (port, receiver) = crate::bounded::<R::Command>(capacity);

	(
		ReactorHandle { port },

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Normal,

			super::Runner::run::<R::Command, R::Event, _, _>(
				move |command:R::Command, out:&mut Outbox<R::Event>| {
					reactor.handle(command, out)
				},

				receiver,

				sink,
			),
		)
		.expect("Reactor spawn requires a Tokio runtime"),
	)
}
