//! # Reactor::Actor::ReactorHandle::Send: enqueue, waiting for capacity
//!
//! ## Contract
//!
//! - `send(command)` MUST wait for capacity and enqueue `command`, or return
//!   `SendError(command)` when the reactor's port is closed.
//!
//! ## Limits
//!
//! - Takes `&self`; the handle is not consumed.

impl<C> super::ReactorHandle<C> {
	/// Enqueue `command`, waiting for capacity.
	pub async fn send(
		&self,

		command: C,
	) -> Result<(), tokio::sync::mpsc::error::SendError<C>> {
		self.port.send(command).await
	}
}
