//! # Reactor::Supervisor::Try_Join_Next: poll for a finished child without waiting
//!
//! ## Contract
//!
//! - `try_join_next()` MUST return the next terminal `ChildExit` if one is
//!   already available, or `None` when no child has finished (or none remain).
//! - Restartable children that panicked and still have restart budget MUST be
//!   restarted and skipped; the method MUST keep polling for another ready
//!   terminal exit.
//!
//! ## Limits
//!
//! - Never awaits and never sleeps; it does not yield to the runtime.
//! - Because each restart consumes budget, the loop is bounded by the sum of
//!   restart budgets of ready children.
//! - Requires a Tokio runtime context to have spawned the children; the poll
//!   itself does not block.

use super::ChildExit;

impl<T> super::Supervisor<T>
where
	T: Send + 'static,

{

	/// Return the next already-finished terminal child exit, if any.
	pub fn try_join_next(&mut self) -> Option<ChildExit<T>> {
		while let Some(joined) = self.tasks.try_join_next_with_id() {
			if let Some(exit) = self.settle_joined(joined) {
				return Some(exit);
			}
		}

		None
	}
}
