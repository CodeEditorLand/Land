//! # Reactor::BytePort::State: report bounds, budget and closure
//!
//! ## Contract
//!
//! - `capacity() -> usize` MUST return the item room currently available
//!   without waiting; `max_capacity()` MUST return the fixed item bound.
//! - `remaining_bytes() -> usize` MUST return the byte budget not yet reserved
//!   by a queued item or an in-flight sender.
//! - `max_bytes() -> usize` MUST return the fixed byte bound.
//! - `cost_of(&value) -> usize` MUST return the cost the port would charge for
//!   `value`.
//! - `close()` MUST mark this port and every clone closed to further sends;
//!   `is_closed()` MUST report that mark or a closed channel.
//!
//! ## Limits
//!
//! - `remaining_bytes` includes bytes that a sender has reserved but not yet
//!   enqueued only as unavailable; it never over-reports free budget.
//! - A closed port may still have queued values waiting in its receiver.

use std::sync::atomic::Ordering;

impl<T> super::BytePort<T> {

	/// Return the item room currently available without waiting.
	pub fn capacity(&self) -> usize { self.sender.capacity() }

	/// Return the fixed item-count bound.
	pub fn max_capacity(&self) -> usize { self.sender.max_capacity() }

	/// Return the byte budget not yet reserved by queued or in-flight sends.
	pub fn remaining_bytes(&self) -> usize { self.bytes.available_permits() }

	/// Return the fixed byte budget.
	pub fn max_bytes(&self) -> usize { self.max_bytes }

	/// Return the byte cost this port charges for `value`.
	pub fn cost_of(&self, value:&T) -> usize { (self.cost)(value) }

	/// Mark this port and its clones closed to further sends.
	pub fn close(&self) { self.closed.store(true, Ordering::Release); }

	/// Report whether the port refuses further sends.
	pub fn is_closed(&self) -> bool {
		self.closed.load(Ordering::Acquire) || self.sender.is_closed()
	}
}
