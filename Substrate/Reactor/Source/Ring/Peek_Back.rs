//! # Reactor::Ring::Peek_Back: borrow the newest retained value
//!
//! ## Contract
//!
//! - `peek_back() -> Option<&T>` MUST return the newest retained value without
//!   removing it, or `None` when empty.
//!
//! ## Limits
//!
//! - Borrows the ring; does not change `len`, `dropped` or order.

impl<T> super::Ring<T> {

	/// Borrow the newest retained value without removing it.
	pub fn peek_back(&self) -> Option<&T> { self.entries.back() }
}
