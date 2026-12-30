//! # Reactor::Supervisor::Wait_All: drain every child to a terminal exit
//!
//! ## Contract
//!
//! - `wait_all()` MUST repeatedly await `join_next` until no child remains and
//!   return every terminal exit in completion order.
//! - Restartable children MUST be restarted as in `join_next`; only terminal
//!   exits are returned.
//!
//! ## Limits
//!
//! - A child that never finishes and is never aborted makes `wait_all` wait
//!   forever; use `shutdown(timeout)` to abort and bound the wait.
//! - Requires a Tokio runtime context.

use super::ChildExit;

impl<T> super::Supervisor<T>
where
	T: Send + 'static,

{

	/// Await and collect every terminal child exit.
	pub async fn wait_all(&mut self) -> Vec<ChildExit<T>> {
		let mut exits = Vec::new();

		while let Some(exit) = self.join_next().await {
			exits.push(exit);
		}

		exits
	}
}
