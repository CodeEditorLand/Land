//! # Reactor::Ring::Get: borrow a retained value by oldest-first index
//!
//! ## Contract
//!
//! - `get(index) -> Option<&T>` MUST return the retained value at `index`
//!   counted from the oldest (`0`) and `None` when `index >= len()`.
//!
//! ## Limits
//!
//! - O(1) through the underlying `VecDeque`; no snapshot is made.

impl<T> super::Ring<T> {

	/// Borrow the value at oldest-first `index`.
	pub fn get(&self, index:usize) -> Option<&T> { self.entries.get(index) }
}
