//! # Reactor::Actor::Spawn_Proactor_In: spawn a proactor into an existing JoinSet
//!
//! ## Contract
//!
//! - `spawn_proactor_in(proactor, capacity, sink, tasks)` MUST create a bounded
//!   completion port of `capacity` (at least one), spawn the batching runner
//!   into `tasks`, and return its `ProactorHandle` together with the spawned
//!   task's `AbortHandle`.
//! - The runner MUST behave exactly like `Actor::spawn_proactor`: FIFO batches
//!   of at most 64, `proactor.completed` per completion, outbox events to
//!   `sink` in order.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise.
//! - Ownership of the task belongs to `tasks`; dropping that set aborts the
//!   runner.
//! - The proactor task ends when every `ProactorHandle` clone is dropped and
//!   the queued completions have been handled.

use super::{Outbox, Proactor, ProactorHandle};

/// Spawn a proactor runner into an existing `JoinSet`.
pub fn spawn_proactor_in<P, S>(
	mut proactor:P,

	capacity:usize,

	sink:S,

	tasks:&mut tokio::task::JoinSet<()>,
) -> (ProactorHandle<P::Completion>, tokio::task::AbortHandle)
where
	P: Proactor,
	S: FnMut(P::Event) + Send + 'static, {
	let (port, receiver) = crate::bounded::<P::Completion>(capacity);

	let handle = ProactorHandle::<P::Completion> { port };

	let abort =
		tasks.spawn(super::Runner::run::<P::Completion, P::Event, _, _>(
			move |completion:P::Completion, out:&mut Outbox<P::Event>| {
				proactor.completed(completion, out)
			},
			receiver,
			sink,
		));

	(handle, abort)
}
