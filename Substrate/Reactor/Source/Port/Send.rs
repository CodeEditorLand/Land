//! # Reactor::Port::Send: enqueue, waiting for capacity
//!
//! ## Contract
//!
//! - `send(value)` MUST wait until the buffer has room and enqueue `value`, or
//!   return `SendError(value)` when the port or channel is closed.
//!
//! ## Limits
//!
//! - The closed mark is checked before waiting; a `close` racing an in-flight
//!   `send` may still let that send complete.

use tokio::sync::mpsc::error::SendError;

impl<T> super::Port<T> {
	/// Enqueue `value`, waiting for capacity.
	pub async fn send(&self, value: T) -> Result<(), SendError<T>> {
		if self.closed.load(std::sync::atomic::Ordering::Acquire) {
			return Err(SendError(value));
		}

		self.sender.send(value).await
	}
}
