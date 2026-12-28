//! # Reactor::BytePort::Try_Send: enqueue without waiting
//!
//! ## Contract
//!
//! - `try_send(value)` MUST return `Ok(())` when both the item buffer and the
//!   byte budget have room, `Full(value)` when either has no room,
//!   `TooLarge(value)` when the value's cost alone exceeds `max_bytes`, and
//!   `Closed(value)` when the port or channel is closed.
//! - A refused value MUST leave the byte budget and item buffer unchanged.
//!
//! ## Limits
//!
//! - Never waits and never drops the value silently.
//! - The item buffer and byte budget are checked in that order only after the
//!   value's cost is known; a permanently oversized value reports `TooLarge`
//!   even when the buffer also happens to be full.

use std::sync::atomic::Ordering;

use tokio::sync::{TryAcquireError, mpsc::error::TrySendError};

use super::ByteTrySendError;

impl<T> super::BytePort<T> {

	/// Enqueue `value` if item room and byte budget allow, without waiting.
	pub fn try_send(&self, value:T) -> Result<(), ByteTrySendError<T>> {
		if self.closed.load(Ordering::Acquire) || self.sender.is_closed() {
			return Err(ByteTrySendError::Closed(value));
		}

		let cost = (self.cost)(&value);

		if cost > self.max_bytes {
			return Err(ByteTrySendError::TooLarge(value));
		}

		let permit =
			match self.bytes.clone().try_acquire_many_owned(cost as u32) {
				Ok(permit) => permit,

				Err(TryAcquireError::Closed) => {
					return Err(ByteTrySendError::Closed(value));
				},

				Err(TryAcquireError::NoPermits) => {
					return Err(ByteTrySendError::Full(value));
				},
			};

		match self.sender.try_send(value) {
			Ok(()) => {
				permit.forget();

				Ok(())
			},

			Err(TrySendError::Full(value)) => {
				Err(ByteTrySendError::Full(value))
			},

			Err(TrySendError::Closed(value)) => {
				Err(ByteTrySendError::Closed(value))
			},
		}
	}
}
