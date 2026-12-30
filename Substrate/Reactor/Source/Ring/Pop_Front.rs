//! # Reactor::Ring::Pop_Front: take the oldest value
//!
//! ## Contract
//!
//! - `pop_front() -> Option<T>` MUST remove and return the oldest retained
//!   value, or `None` when empty.
//!
//! ## Limits
//!
//! - Popping does not change `dropped`.

impl<T> super::Ring<T> {

	/// Remove and return the oldest retained value.
	pub fn pop_front(&mut self) -> Option<T> { self.entries.pop_front() }
}
