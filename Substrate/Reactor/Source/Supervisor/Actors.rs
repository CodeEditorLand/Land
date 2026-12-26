//! # Reactor::Supervisor::Actors: supervise Actor::Reactor and Proactor tasks
//!
//! ## Contract
//!
//! - `spawn_reactor(reactor, capacity, sink)` on `Supervisor<()>` MUST spawn
//!   the reactor's bounded batching runner as a supervised child (equivalent to
//!   `Actor::spawn`, but owned by this supervisor) and return the typed
//!   `ReactorHandle` together with the child id.
//! - `spawn_proactor(proactor, capacity, sink)` on `Supervisor<()>` MUST do the
//!   same for `Actor::Proactor`, returning the `ProactorHandle` and the child
//!   id.
//! - The child's `Completed(())` exit is reported when every handle clone is
//!   dropped or closed and the queued items have drained; aborting the child
//!   cancels the runner task and is reported as `Cancelled`.
//!
//! ## Limits
//!
//! - Only `Supervisor<()>` can own actor runners because their task output is
//!   `()`; use `spawn`/`spawn_restartable` for children with other outputs.
//! - A supervised actor is not restarted on panic; restarting a stateful actor
//!   would need a fresh state factory and is left to the caller.
//! - Requires a Tokio runtime context; panics otherwise.

use super::ChildId;

impl super::Supervisor<()> {
	/// Spawn an `Actor::Reactor` runner as a supervised child.
	pub fn spawn_reactor<R, S>(
		&mut self,

		reactor:R,

		capacity:usize,

		sink:S,
	) -> (crate::Actor::ReactorHandle<R::Command>, ChildId)
	where
		R: crate::Actor::Reactor,
		S: FnMut(R::Event) + Send + 'static, {
		let (handle, abort) =
			crate::Actor::spawn_in(reactor, capacity, sink, &mut self.tasks);

		let child = self.register(abort, None, 0);

		(handle, child)
	}

	/// Spawn an `Actor::Proactor` runner as a supervised child.
	pub fn spawn_proactor<P, S>(
		&mut self,

		proactor:P,

		capacity:usize,

		sink:S,
	) -> (crate::Actor::ProactorHandle<P::Completion>, ChildId)
	where
		P: crate::Actor::Proactor,
		S: FnMut(P::Event) + Send + 'static, {
		let (handle, abort) = crate::Actor::spawn_proactor_in(
			proactor,
			capacity,
			sink,
			&mut self.tasks,
		);

		let child = self.register(abort, None, 0);

		(handle, child)
	}
}
