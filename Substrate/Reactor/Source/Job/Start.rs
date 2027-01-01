//! # Reactor::Job::Start: spawn one keyed single-flight job broker
//!
//! ## Contract
//!
//! - `start(options, sink)` MUST normalize `options`, spawn the forwarding
//!   completion proactor and its `Operations` runtime with
//!   `options.completion_capacity` and `options.max_in_flight`, publish the
//!   initial `Snapshot` through `Latest`, spawn the session actor with
//!   `options.capacity`, store the session's own actor handle in the shared
//!   slot so completions reach the actor mailbox, and return the `Handle` plus
//!   the session task's `JoinHandle`.
//! - The forwarding sink MUST try to enqueue each completion without waiting
//!   and fall back to an awaited send only when the bounded mailbox is full; at
//!   most `max_in_flight` completions can need that fallback because each
//!   admitted operation settles exactly once.
//!
//! ## Limits
//!
//! - Must be called inside a Tokio runtime context; panics otherwise, exactly
//!   like `Actor::spawn` and `spawn_operations`.
//! - The session task ends when every `Handle` clone and the stored self-handle
//!   are dropped and the queued commands were handled; awaiting the returned
//!   `JoinHandle` after dropping the last handle observes graceful shutdown.

use std::{
	marker::PhantomData,
	sync::{Arc, Mutex},
};

use tokio::task::JoinHandle;

use super::{
	Command_Impl::{ActorSlot, Command, lock_slot},
	Event_Impl::Event,
	Forward_Impl::Forward,
	Handle_Impl::Handle,
	Options_Impl::Options,
	Session_Impl::Session,
	Snapshot_Impl::Snapshot,
};

use crate::{Actor::spawn, Latest, spawn_operations};

/// Spawn one job broker on the current Tokio runtime.
pub fn start<K, T, E>(
	options:Options,

	sink:impl FnMut(Event<K, E>) + Send + 'static,
) -> (Handle<K, T, E>, JoinHandle<()>)

where
	K: Clone + Ord + Send + Sync + 'static,

	T: Clone + Send + 'static,

	E: Clone + Send + Sync + 'static, {

	let options = options.normalized();

	let capacity = options.capacity;

	let slot:ActorSlot<K, T, E> = Arc::new(Mutex::new(None));

	let slot_for_sink = Arc::clone(&slot);

	let (operations, forward_task) = spawn_operations::<T, E, Forward<T, E>, _>(
		Forward(PhantomData),

		options.completion_capacity,

		options.max_in_flight,

		move |completion| {
			let target = lock_slot(&slot_for_sink).clone();

			let Some(actor) = target else {
				return;
			};

			let retry = actor.clone();

			match actor.try_send(Command::Completed(completion)) {
				Ok(()) => {},

				Err(tokio::sync::mpsc::error::TrySendError::Full(pending)) => {
					// At most `max_in_flight` completions can need this
					// bounded fallback: each admitted operation settles once.
					let _ = Hosted::Execution::Spawn::Owned(
						Hosted::Execution::Lane::ExecutionLane::Background,

						async move {
							let _ = retry.send(pending).await;
						},
					);
				},

				Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => {},
			}
		},
	);

	let view:Latest<Arc<Snapshot<K, E>>> = Latest::new(Arc::new(Snapshot {
		generation:0,
		in_flight:0,
		closed:false,
		max_in_flight:options.max_in_flight,
		counters:Default::default(),
		ledger:Vec::new(),
		ledger_dropped:0,
		runtime:Some(operations.metrics()),
	}));

	let (actor, task) = spawn(
		Session::new(
			options,

			operations,

			forward_task,

			Arc::clone(&slot),

			view.clone(),
		),

		capacity,

		sink,
	);

	*lock_slot(&slot) = Some(actor.clone());

	(Handle::new(actor, view), task)
}
