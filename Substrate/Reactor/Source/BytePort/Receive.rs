//! # Reactor::BytePortReceiver::Receive: receive values and release their bytes
//!
//! ## Contract
//!
//! - `recv()` MUST await the next queued value and, before returning it,
//!   release `cost(&value)` bytes back to the shared budget.
//! - `try_recv()` MUST return the next queued value without waiting and release
//!   its bytes; it MUST return the raw Tokio `TryRecvError` when the queue is
//!   empty or closed.
//! - `close()` MUST close the channel to further sends and close the byte
//!   budget so blocked senders wake with `Closed`; already queued values MUST
//!   remain receivable until drained.
//! - `len`, `is_empty`, `is_closed`, `capacity` and `max_capacity` MUST mirror
//!   the underlying bounded receiver.
//!
//! ## Limits
//!
//! - Releasing bytes for a value whose cost changed after enqueue cannot be
//!   detected; the cost closure must be deterministic for a given value.
//! - A closed receiver still drains queued values, but `add_permits` on the
//!   closed budget no longer admits senders.

use tokio::sync::mpsc::error::TryRecvError;

impl<T> super::BytePortReceiver<T> {

	/// Await the next queued value, releasing its bytes first.
	pub async fn recv(&mut self) -> Option<T> {
		let value = self.receiver.recv().await?;

		let cost = (self.cost)(&value);

		self.bytes.add_permits(cost);

		Some(value)
	}

	/// Receive the next queued value without waiting, releasing its bytes.
	pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
		let value = self.receiver.try_recv()?;

		let cost = (self.cost)(&value);

		self.bytes.add_permits(cost);

		Ok(value)
	}

	/// Close the channel to further sends and wake blocked senders.
	pub fn close(&mut self) {
		self.receiver.close();

		self.bytes.close();
	}

	/// Number of values currently queued.
	pub fn len(&self) -> usize { self.receiver.len() }

	/// Whether no values are currently queued.
	pub fn is_empty(&self) -> bool { self.receiver.is_empty() }

	/// Whether the receiving half has been closed.
	pub fn is_closed(&self) -> bool { self.receiver.is_closed() }

	/// Item room currently available to senders.
	pub fn capacity(&self) -> usize { self.receiver.capacity() }

	/// Fixed item-count bound of the channel.
	pub fn max_capacity(&self) -> usize { self.receiver.max_capacity() }
}
