//! # Reactor::Supervisor::Spawn: register one child task
//!
//! ## Contract
//!
//! - `spawn(future)` MUST spawn `future` into the supervisor's `JoinSet`,
//!   register it under a fresh `ChildID` with no restart factory, and return
//!   that id.
//! - The child MUST be tracked immediately so a later `abort(child)` or
//!   `join_next()` addresses it.
//!
//! ## Limits
//!
//! - Requires a Tokio runtime context; panics otherwise (Tokio `JoinSet`
//!   semantics).
//! - A plain child is never restarted, even when it panics.

use std::future::Future;

use tokio::task::AbortHandle;

use super::{ChildID, ChildRecord, Factory};

impl<T> super::Supervisor<T>
where
	T: Send + 'static,

{

	/// Spawn one plain child task and return its supervisor-local id.
	pub fn spawn<F>(&mut self, future:F) -> ChildID
	where
		F: Future<Output = T> + Send + 'static, {
		let abort = self.tasks.spawn(future);

		self.register(abort, None, 0)
	}

	/// Record a newly spawned task under a fresh child id.
	pub(super) fn register(
		&mut self,

		abort:AbortHandle,

		factory:Option<Factory<T>>,

		max_restarts:u32,
	) -> ChildID {
		let id = ChildID::new(self.next_id);

		self.next_id = self.next_id.saturating_add(1);

		self.track(
			abort.id(),

			id,

			ChildRecord { id, factory, restarts:0, max_restarts },

			abort,
		);

		id
	}
}
