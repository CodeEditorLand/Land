//! # Reactor::Ring::Is_Full: report whether the next push evicts
//!
//! ## Contract
//!
//! - `is_full() -> bool` MUST be true exactly when `capacity() > 0` and `len()
//!   >= capacity()`.
//! - A zero-capacity ring MUST report `false` (it is permanently empty and
//!   refuses every push by returning the value).
//!
//! ## Limits
//!
//! - Reflects the current fill level only; `push` may still be called on a full
//!   ring and returns the evicted value.

impl<T> super::Ring<T> {

	/// Report whether the ring holds its full non-zero capacity.
	pub fn is_full(&self) -> bool {
		self.capacity > 0 && self.entries.len() >= self.capacity
	}
}
