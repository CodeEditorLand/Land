//! # Reactor::Port::Capacity: report remaining buffer capacity
//!
//! ## Contract
//!
//! - `capacity() -> usize` MUST return the number of values that can still be
//!   enqueued without waiting.
//!
//! ## Limits
//!
//! - Decreases as values are queued and rises as they are received.

impl<T> super::Port<T> {

	/// Return the remaining buffer capacity.
	pub fn capacity(&self) -> usize { self.sender.capacity() }
}
