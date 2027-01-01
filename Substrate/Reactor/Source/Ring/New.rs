//! # Reactor::Ring::New: build a bounded ring
//!
//! ## Contract
//!
//! - `new(capacity) -> Self` MUST build an empty ring bounded to `capacity`.
//!
//! ## Limits
//!
//! - A zero capacity is preserved; the ring then retains nothing.

impl<T> super::Ring<T> {
	/// Build an empty ring bounded to `capacity`.
	pub fn new(capacity: usize) -> Self {
		Self {
			capacity,

			entries: std::collections::VecDeque::with_capacity(capacity),

			dropped: 0,
		}
	}
}
