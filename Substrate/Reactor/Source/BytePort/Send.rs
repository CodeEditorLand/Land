//! # Reactor::BytePort::Send: enqueue, waiting for item room and byte budget
//!
//! ## Contract
//!
//! - `send(value)` MUST reserve `cost(&value)` bytes, wait for an item slot,
//!   and enqueue `value`; on success the reservation is transferred to the
//!   queued item (released when the receiver receives it).
//! - It MUST return `Closed(value)` when the port is closed, the receiver is
//!   gone or the byte budget is closed, and `TooLarge(value)` when the value's
//!   cost alone exceeds `max_bytes`.
//! - Dropping the returned future before it resolves MUST NOT lose bytes or
//!   enqueue the value: an acquired reservation is returned to the budget and
//!   an enqueued item keeps its reservation.
//!
//! ## Limits
//!
//! - The closed mark is checked before and after waiting for bytes; a `close`
//!   racing an in-flight `send` may still let that send complete.
//! - While waiting for an item slot the sender holds its byte reservation, so
//!   other senders cannot spend those bytes until it enqueues or is cancelled.

use std::sync::atomic::Ordering;

use tokio::sync::mpsc::error::SendError;

use super::ByteSendError;

impl<T> super::BytePort<T> {
	/// Enqueue `value`, waiting for item capacity and byte budget.
	pub async fn send(&self, value: T) -> Result<(), ByteSendError<T>> {
		if self.closed.load(Ordering::Acquire) {
			return Err(ByteSendError::Closed(value));
		}

		let cost = (self.cost)(&value);

		if cost > self.max_bytes {
			return Err(ByteSendError::TooLarge(value));
		}

		let Ok(permit) =
			self.bytes.clone().acquire_many_owned(cost as u32).await
		else {
			return Err(ByteSendError::Closed(value));
		};

		if self.closed.load(Ordering::Acquire) {
			return Err(ByteSendError::Closed(value));
		}

		match self.sender.send(value).await {
			Ok(()) => {
				// The queued item now owns these bytes until it is received.
				permit.forget();

				Ok(())
			},

			Err(SendError(value)) => Err(ByteSendError::Closed(value)),
		}
	}
}
