//! # Reactor::Port::Try_Send: enqueue without waiting
//!
//! ## Contract
//!
//! - `try_send(value)` MUST return `Ok(())` when queued, `Full(value)` when the
//!   buffer is full, and `Closed(value)` when the port or channel is closed.
//!
//! ## Limits
//!
//! - Never waits and never drops the value silently.

use tokio::sync::mpsc::error::TrySendError;

impl<T> super::Port<T> {
	/// Enqueue `value` if there is room, without waiting.
	pub fn try_send(&self, value: T) -> Result<(), TrySendError<T>> {
		if self.closed.load(std::sync::atomic::Ordering::Acquire) {
			return Err(TrySendError::Closed(value));
		}

		self.sender.try_send(value)
	}
}
