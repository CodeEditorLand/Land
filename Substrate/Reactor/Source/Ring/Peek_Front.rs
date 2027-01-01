//! # Reactor::Ring::Peek_Front: borrow the oldest retained value
//!
//! ## Contract
//!
//! - `peek_front() -> Option<&T>` MUST return the oldest retained value without
//!   removing it, or `None` when empty.
//!
//! ## Limits
//!
//! - Borrows the ring; does not change `len`, `dropped` or order.

impl<T> super::Ring<T> {

	/// Borrow the oldest retained value without removing it.
	pub fn peek_front(&self) -> Option<&T> { self.entries.front() }
}
