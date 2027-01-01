//! # Reactor::Actor::ReactorHandle::Try_Send: enqueue without waiting
//!
//! ## Contract
//!
//! - `try_send(command)` MUST return `Ok(())` when queued, `Full(command)` when
//!   the command port is full, and `Closed(command)` when it is closed.
//!
//! ## Limits
//!
//! - Never waits and never drops the command silently.

impl<C> super::ReactorHandle<C> {
	/// Enqueue `command` if there is room, without waiting.
	pub fn try_send(
		&self,

		command: C,
	) -> Result<(), tokio::sync::mpsc::error::TrySendError<C>> {
		self.port.try_send(command)
	}
}
