//! # Reactor::Supervisor::Shutdown: abort every child and bound the drain
//!
//! ## Contract
//!
//! - `shutdown(timeout)` MUST abort every child, then join children until the
//!   set is empty or `timeout` elapses; it MUST return `true` when every child
//!   was joined and `false` when the timeout elapsed first.
//! - During shutdown no child MUST be restarted, even if a child panicked
//!   before it was aborted.
//! - A timeout whose deadline overflows the monotonic clock MUST be treated as
//!   no deadline rather than panicking.
//! - On success, child and abort-handle bookkeeping MUST be empty.
//!
//! ## Limits
//!
//! - On timeout, remaining children stay in the set and remain tracked; a later
//!   `shutdown` can finish draining them, and dropping the supervisor aborts
//!   them again.
//! - A zero timeout only returns `true` when the set is already empty; aborted
//!   tasks have not been polled yet at that point.
//! - Requires a Tokio runtime context with a timer when `timeout` is finite.

use std::time::Duration;

use tokio::task::Id;

impl<T> super::Supervisor<T>
where
	T: Send + 'static,
{
	/// Abort every child and wait up to `timeout` for all of them to finish.
	pub async fn shutdown(&mut self, timeout:Duration) -> bool {
		self.tasks.abort_all();

		if timeout.is_zero() && !self.tasks.is_empty() {
			return false;
		}

		let deadline = tokio::time::Instant::now().checked_add(timeout);

		loop {
			if self.tasks.is_empty() {
				self.children.clear();

				self.handles.clear();

				return true;
			}

			let joined = match deadline {
				Some(at) => {
					match tokio::time::timeout_at(
						at,
						self.tasks.join_next_with_id(),
					)
					.await
					{
						Ok(joined) => joined,

						Err(_) => return false,
					}
				},

				None => self.tasks.join_next_with_id().await,
			};

			match joined {
				Some(Ok((task_id, _value))) => {
					self.forget_task(task_id);
				},

				Some(Err(error)) => {
					self.forget_task(error.id());
				},

				None => {
					self.children.clear();

					self.handles.clear();

					return true;
				},
			}
		}
	}

	/// Drop bookkeeping for one joined task without reporting or restarting.
	pub(super) fn forget_task(&mut self, task_id:Id) {
		if let Some(record) = self.children.remove(&task_id) {
			self.handles.remove(&record.id);
		}
	}
}
