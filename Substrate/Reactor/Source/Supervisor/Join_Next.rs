//! # Reactor::Supervisor::Join_Next: await the next terminal child exit
//!
//! ## Contract
//!
//! - `join_next()` MUST await the next finished child and return its terminal
//!   `ChildExit`, or `None` when no child remains.
//! - When a restartable child panics and restarts remain, `join_next()` MUST
//!   invoke its factory, spawn the replacement under the same `ChildId`, and
//!   keep waiting for a terminal exit instead of reporting the restart.
//! - A panicking factory during a restart MUST be reported as a terminal
//!   `ChildOutcome::Panicked` with the restarts already spent; it MUST NOT
//!   unwind through `join_next`.
//! - A cancelled child MUST be reported as `ChildOutcome::Cancelled` and MUST
//!   NOT be restarted.
//!
//! ## Limits
//!
//! - Requires a Tokio runtime context.
//! - Each restarted panic still prints through the installed panic hook before
//!   Tokio converts it to a `JoinError`.
//! - The panic payload is dropped; no error value is available to report.
//! - A restart resets no state: the factory is called fresh and the previous
//!   future was dropped when its task unwound.

use tokio::task::{Id, JoinError};

use super::{ChildExit, ChildOutcome};

impl<T> super::Supervisor<T>
where
	T: Send + 'static,
{
	/// Await the next terminal child exit after applying restarts.
	pub async fn join_next(&mut self) -> Option<ChildExit<T>> {
		loop {
			let joined = self.tasks.join_next_with_id().await?;

			if let Some(exit) = self.settle_joined(joined) {
				return Some(exit);
			}
		}
	}

	/// Apply the restart policy to one joined task and report its exit when
	/// terminal; returns `None` when the child was restarted or was untracked.
	pub(super) fn settle_joined(
		&mut self,

		joined:Result<(Id, T), JoinError>,
	) -> Option<ChildExit<T>> {
		match joined {
			Ok((task_id, value)) => {
				let record = self.children.remove(&task_id)?;

				self.handles.remove(&record.id);

				Some(ChildExit {
					child:record.id,

					outcome:ChildOutcome::Completed(value),

					restarts:record.restarts,
				})
			},

			Err(error) => {
				let task_id = error.id();

				let mut record = self.children.remove(&task_id)?;

				self.handles.remove(&record.id);

				if error.is_panic()
					&& record.restarts < record.max_restarts
					&& record.factory.is_some()
				{
					record.restarts += 1;

					self.restarts_total = self.restarts_total.saturating_add(1);

					let factory = record.factory.as_mut()?;

					let spawned = std::panic::catch_unwind(
						std::panic::AssertUnwindSafe(|| factory()),
					);

					let future = match spawned {
						Ok(future) => future,

						Err(_) => {
							return Some(ChildExit {
								child:record.id,

								outcome:ChildOutcome::Panicked,

								restarts:record.restarts,
							});
						},
					};

					let abort = self.tasks.spawn(future);

					let new_task_id = abort.id();

					let child = record.id;

					self.children.insert(new_task_id, record);

					self.handles.insert(child, abort);

					return None;
				}

				let outcome = if error.is_panic() {
					ChildOutcome::Panicked
				} else {
					ChildOutcome::Cancelled
				};

				Some(ChildExit {
					child:record.id,

					outcome,

					restarts:record.restarts,
				})
			},
		}
	}
}
