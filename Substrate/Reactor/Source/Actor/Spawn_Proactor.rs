//! # Reactor::Actor::Spawn_Proactor: spawn a proactor on the current Tokio runtime
//!
//! ## Contract
//!
//! - `spawn_proactor(proactor, capacity, sink)` MUST mirror `spawn`: create a
//!   bounded completion port of `capacity` (at least one), spawn the batching
//!   runner through `Hosted::Execution::Spawn::Owned` on the current Tokio
//!   runtime, call `proactor.completed` for each completion, then pass the
//!   batch's outbox events to `sink` in order.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise.
//! - The proactor task ends when every `ProactorHandle` clone is dropped and
//!   the queued completions have been handled.

use super::{Outbox, Proactor, ProactorHandle};

/// Spawn a proactor onto the current Tokio runtime.
pub fn spawn_proactor<P, S>(
	mut proactor:P,

	capacity:usize,

	sink:S,
) -> (ProactorHandle<P::Completion>, tokio::task::JoinHandle<()>)

where
	P: Proactor,

	S: FnMut(P::Event) + Send + 'static, {

	let (port, receiver) = crate::bounded::<P::Completion>(capacity);

	(
		ProactorHandle::<P::Completion> { port },

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Normal,

			super::Runner::run::<P::Completion, P::Event, _, _>(
				move |completion:P::Completion, out:&mut Outbox<P::Event>| {
					proactor.completed(completion, out)
				},

				receiver,

				sink,
			),
		)
		.expect("Reactor proactor spawn requires a Tokio runtime"),
	)
}
