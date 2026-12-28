//! # Reactor::Ring::Capacity: report the fixed bound
//!
//! ## Contract
//!
//! - `capacity() -> usize` MUST return the fixed bound given to `new`.
//!
//! ## Limits
//!
//! - The capacity never changes after construction.

impl<T> super::Ring<T> {

	/// Return the fixed maximum number of retained values.
	pub fn capacity(&self) -> usize { self.capacity }
}
