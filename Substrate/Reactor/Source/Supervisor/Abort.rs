//! # Reactor::Supervisor::Abort: cancel addressed children
//!
//! ## Contract
//!
//! - `abort(child)` MUST request cancellation of the addressed tracked child
//!   and return `true`; for an unknown or already-joined child it MUST return
//!   `false` and do nothing.
//! - `abort_all()` MUST request cancellation of every child currently in the
//!   set.
//! - Aborting MUST NOT remove a child from tracking: its terminal `Cancelled`
//!   exit is still reported by `join_next`, `try_join_next` or `wait_all`, and
//!   its id remains `contains`-true until that exit is joined.
//!
//! ## Limits
//!
//! - Cancellation is cooperative at await points; a child that never yields
//!   cannot be preempted, though Tokio may drop its future when the runtime
//!   polls the abort.
//! - Aborting a child that already finished but has not been joined is a no-op
//!   on the task; its actual result is still reported when joined.
//! - Aborted children are never restarted, even with restart budget left.

use super::ChildID;

impl<T> super::Supervisor<T>
where
	T: 'static,

{

	/// Request cancellation of the addressed tracked child.
	pub fn abort(&mut self, child:ChildID) -> bool {
		match self.handles.get(&child) {
			Some(handle) => {
				handle.abort();

				true
			},

			None => false,
		}
	}

	/// Request cancellation of every child currently in the set.
	pub fn abort_all(&mut self) { self.tasks.abort_all(); }
}
